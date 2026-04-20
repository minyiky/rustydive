//! Buhlmann deco planner — implements [`DecoPlanner`] using a simulated ascent.
//!
//! Starting from the current tissue state and depth, the planner ascends in
//! 3 m increments at 10 m/min using the injected [`AscentLoader`] (Schreiner).
//! At each level it checks whether the ceiling (via the injected
//! [`CeilingCalculator`] with a linearly interpolated GF) blocks further
//! ascent. If blocked, it waits in 10-second steps using the injected
//! [`TissueLoader`] (Haldane) until the ceiling clears, recording the stop.
//! Repeats until the simulated diver reaches the surface.

use libm::{floorf, roundf};

use crate::entities::{
    bar_delta_to_metres, depth_to_p_amb, DecoSchedule, DecoStop, Gas, TissueState, P_SURFACE,
};
use crate::usecases::{CeilingCalculator, DecoPlanner, GradientFactorCalculator, TissueLoader};

/// Stop interval: deepest stop rounded up to the nearest 3 m increment.
const STOP_INTERVAL_M: f32 = 3.0;

/// Waiting increment at each deco stop in seconds (matches OSTC4's 10 s step).
const STOP_INCREMENT_SECONDS: u32 = 10;

/// Maximum seconds to wait at a single stop before giving up (999 min cap).
const MAX_STOP_SECONDS: u32 = 999 * 60;

#[allow(dead_code)]
pub struct BuhlmannDeco<C, L, G> {
    ceiling: C,
    loader: L,
    gf_calc: G,
}

impl<C, L, G> BuhlmannDeco<C, L, G> {
    pub fn new(ceiling: C, loader: L, gf_calc: G) -> Self {
        Self {
            ceiling,
            loader,
            gf_calc,
        }
    }
}

impl<C: CeilingCalculator, L: TissueLoader, G: GradientFactorCalculator> DecoPlanner
    for BuhlmannDeco<C, L, G>
{
    fn ceiling(&self, tissues: &[TissueState; 16], p_amb: f32) -> f32 {
        self.ceiling.ceiling(tissues, self.gf_calc.gf(p_amb))
    }

    fn plan(&mut self, tissues: &[TissueState; 16], gas: &Gas, p_amb: f32) -> DecoSchedule {
        // If the current ceiling uing the GF high value is above the surface we do not need to do any deco stops
        if self.ceiling.ceiling(tissues, self.gf_calc.gf_high()) <= P_SURFACE {
            return DecoSchedule::empty();
        }

        // create a local mutable copy of the tissues
        let mut local_tissues = *tissues;

        // Find the first stop by ascending 3 m at a time with gf_low until the ceiling blocks.
        // This mirrors OSTC4's approach: tissue off-gassing during ascent is accounted for,
        // so the first stop depth can be shallower than a static ceiling computation suggests.
        let cur_depth_m = bar_delta_to_metres(p_amb - P_SURFACE);
        let mut next_stop_m = floorf(cur_depth_m / STOP_INTERVAL_M) * STOP_INTERVAL_M;
        let mut p_cur = p_amb;

        // If the current depth is not on the 3 m grid, snap to it first using
        // the generic load_ascent so the Schreiner equation uses the correct dt.
        let p_grid = depth_to_p_amb(next_stop_m);
        if p_cur > p_grid {
            let dist_m = bar_delta_to_metres(p_cur - p_grid);
            local_tissues =
                self.loader
                    .load_ascent(local_tissues, gas, p_cur, p_grid, dist_m / 10.0);
            p_cur = p_grid;
        }

        loop {
            let target_m = next_stop_m - STOP_INTERVAL_M;
            if target_m <= 0.0 {
                break;
            }
            let p_target = depth_to_p_amb(target_m);
            let trial = self
                .loader
                .load_ascent_3m(local_tissues, gas, p_cur, p_target);
            let raw_ceiling = self.ceiling.ceiling(&trial, self.gf_calc.gf_low());

            if raw_ceiling > p_target {
                // Overshoot: ceiling is deeper than the target stop; stay at current level.
                break;
            }

            // We can safely ascend to target — commit the ascent.
            local_tissues = trial;
            p_cur = p_target;
            next_stop_m = target_m;

            // Stop if the raw ceiling rounds UP to this 3 m level (i.e. ceiling falls
            // inside the interval (target − 3 m, target]).  This mirrors OSTC4's logic
            // which uses `gStop ≥ gPressure` after rounding the ceiling to the nearest
            // 3 m stop increment.
            let p_one_shallower = depth_to_p_amb(if target_m > STOP_INTERVAL_M {
                target_m - STOP_INTERVAL_M
            } else {
                0.0
            });
            if raw_ceiling > p_one_shallower {
                break;
            }
        }

        self.gf_calc.record_stop(depth_to_p_amb(next_stop_m));

        let mut schedule = DecoSchedule::empty();

        while next_stop_m > 0.0 {
            next_stop_m -= STOP_INTERVAL_M;
            let p_next_stop = if next_stop_m <= 0.0 {
                P_SURFACE
            } else {
                depth_to_p_amb(next_stop_m)
            };
            let mut stop_seconds = 0u32;
            let gf = self.gf_calc.gf(p_next_stop);

            // Cascade: coarse 2-min steps while the ceiling won't clear within 2 min,
            // then 1-min steps, then 10-sec steps to the exact point.
            macro_rules! step_until_close {
                ($load:ident, $secs:expr) => {
                    loop {
                        if stop_seconds + $secs >= MAX_STOP_SECONDS {
                            break;
                        }
                        let test = self.loader.$load(local_tissues, gas, p_cur);
                        let trial = self.loader.load_ascent_3m(test, gas, p_cur, p_next_stop);
                        if self.ceiling.ceiling(&trial, gf) <= p_next_stop {
                            break; // ceiling clears within this step — switch to finer resolution
                        }
                        local_tissues = test;
                        stop_seconds += $secs;
                    }
                };
            }

            step_until_close!(load_2min, 120);
            step_until_close!(load_1min, 60);

            // Fine 10-second steps to the exact ascent point.
            loop {
                let trial = self
                    .loader
                    .load_ascent_3m(local_tissues, gas, p_cur, p_next_stop);
                if self.ceiling.ceiling(&trial, gf) <= p_next_stop {
                    local_tissues = trial;
                    break;
                }
                local_tissues = self.loader.load_10s(local_tissues, gas, p_cur);
                stop_seconds += STOP_INCREMENT_SECONDS;
                if stop_seconds >= MAX_STOP_SECONDS {
                    break;
                }
            }

            if stop_seconds > 0 {
                let stop_depth_m = roundf(bar_delta_to_metres(p_cur - P_SURFACE));
                schedule
                    .stops
                    .push(DecoStop::new(stop_depth_m, stop_seconds))
                    .ok();
            }

            p_cur = p_next_stop;
        }

        schedule
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    // ── Unit tests (search logic only) ───────────────────────────────────────
    mod unit {
        use super::*;
        use crate::entities::{DiveConfig, Gas};
        use crate::usecases::buhlmann::GfCalculator;

        /// Ceiling calculator that always returns a fixed value.
        struct ConstCeiling {
            value: f32,
        }

        impl CeilingCalculator for ConstCeiling {
            fn ceiling(&self, _tissues: &[TissueState; 16], _gf: f32) -> f32 {
                self.value
            }
        }

        /// Loader that leaves tissues unchanged (identity transform).
        struct IdentityLoader;

        impl TissueLoader for IdentityLoader {
            fn load(
                &self,
                tissues: [TissueState; 16],
                _gas: &Gas,
                _p_amb: f32,
                _dt_minutes: f32,
            ) -> [TissueState; 16] {
                tissues
            }

            fn load_ascent(
                &self,
                tissues: [TissueState; 16],
                _gas: &Gas,
                _p_start: f32,
                _p_end: f32,
                _dt_minutes: f32,
            ) -> [TissueState; 16] {
                tissues
            }
        }

        fn planner(ceiling_value: f32) -> BuhlmannDeco<ConstCeiling, IdentityLoader, GfCalculator> {
            BuhlmannDeco::new(
                ConstCeiling {
                    value: ceiling_value,
                },
                IdentityLoader,
                GfCalculator::new(&DiveConfig::DEFAULT),
            )
        }

        fn loaded_tissues() -> [TissueState; 16] {
            core::array::from_fn(|_| TissueState::new(3.0, 0.0))
        }

        /// When the ceiling is always below the surface, no stops are needed.
        #[test]
        fn plan_returns_empty_when_ceiling_below_surface() {
            // Arrange — ceiling permanently at 0 (never a deco obligation)
            let mut planner = planner(0.0);

            // Act
            let schedule = planner.plan(&loaded_tissues(), &Gas::AIR, 4.0);

            // Assert
            assert!(schedule.stops.is_empty());
        }

        /// When the ceiling is already above the surface and identity loader
        /// never changes the tissues, the planner must not loop forever.
        /// It should return at least one stop.
        #[test]
        fn plan_records_at_least_one_stop_when_ceiling_above_surface() {
            // Arrange — ceiling permanently above surface (2.0 bar > P_SURFACE)
            // The IdentityLoader means tissues never change, so this tests that
            // the planner has a maximum-minutes guard per stop level.
            let mut planner = planner(2.0);

            // Act — would infinite-loop without a guard
            let schedule = planner.plan(&loaded_tissues(), &Gas::AIR, 4.0);

            // Assert
            assert!(!schedule.stops.is_empty());
        }
    }

    // ── Reference tests (full dive simulation vs Python microdeco ZHL-16C-GF) ─
    mod reference {
        use super::*;
        use crate::entities::{DiveConfig, Gas, TissueState, METRES_TO_BAR, P_SURFACE};
        use crate::usecases::buhlmann::{BuhlmannCeiling, BuhlmannTissueLoader, GfCalculator};
        use crate::usecases::TissueLoader;

        fn planner_with(
            config: &DiveConfig,
        ) -> BuhlmannDeco<BuhlmannCeiling, BuhlmannTissueLoader, GfCalculator> {
            BuhlmannDeco::new(
                BuhlmannCeiling,
                BuhlmannTissueLoader,
                GfCalculator::new(config),
            )
        }

        /// Reference scenario: 65 m air dive, 30 min bottom time, GF 45/85.
        ///
        /// Descent at 20 m/min (Schreiner), 30 min bottom (Haldane), then plan().
        /// Expected stops validated against the OSTC4 buehlmann_calc_deco reference
        /// (WVP = 0.0493 bar, Schreiner 1971):
        ///   30 m:1  27 m:2  24 m:3  21 m:4  18 m:6  15 m:8  12 m:14  9 m:21  6 m:38  3 m:74
        ///   Total: 171 min
        /// Stop depths are asserted exactly; times allowed ±5 min.
        #[test]
        fn plan_65m_30min_air_matches_reference() {
            let config = DiveConfig {
                gf_low: 0.45,
                gf_high: 0.85,
            };
            let mut planner = planner_with(&config);
            let loader = BuhlmannTissueLoader;

            let p_bottom = P_SURFACE + 65.0 * METRES_TO_BAR;
            let p_n2_surface: f32 = 0.7617;

            let mut tissues: [TissueState; 16] =
                core::array::from_fn(|_| TissueState::new(p_n2_surface, 0.0));

            // Descent: 65 m at 20 m/min (Schreiner)
            tissues = loader.load_ascent(tissues, &Gas::AIR, P_SURFACE, p_bottom, 65.0 / 20.0);

            // Bottom time: 30 min at 65 m (Haldane)
            tissues = loader.load(tissues, &Gas::AIR, p_bottom, 30.0);

            let schedule = planner.plan(&tissues, &Gas::AIR, p_bottom);

            let expected: &[(f32, u32)] = &[
                (30.0, 60),
                (27.0, 120),
                (24.0, 180),
                (21.0, 240),
                (18.0, 360),
                (15.0, 480),
                (12.0, 840),
                (9.0, 1260),
                (6.0, 2280),
                (3.0, 4440),
            ];

            assert_eq!(
                schedule.stops.len(),
                expected.len(),
                "expected {} stops, got {}: {:#?}",
                expected.len(),
                schedule.stops.len(),
                schedule.stops
            );

            for (i, (stop, &(exp_depth, exp_secs))) in
                schedule.stops.iter().zip(expected.iter()).enumerate()
            {
                assert_eq!(stop.depth_m, exp_depth, "stop {i}: depth mismatch");
                assert!(
                    (stop.time_seconds as i32 - exp_secs as i32).abs() <= 300,
                    "stop {i} at {exp_depth}m: expected ~{exp_secs}s, got {}s",
                    stop.time_seconds
                );
            }
        }
    }

    // ── Integration tests (real Buhlmann implementations) ────────────────────
    mod integration {
        use super::*;
        use crate::entities::{DiveConfig, P_SURFACE};
        use crate::usecases::buhlmann::{BuhlmannCeiling, BuhlmannTissueLoader, GfCalculator};

        fn planner_with(
            config: &DiveConfig,
        ) -> BuhlmannDeco<BuhlmannCeiling, BuhlmannTissueLoader, GfCalculator> {
            BuhlmannDeco::new(
                BuhlmannCeiling,
                BuhlmannTissueLoader,
                GfCalculator::new(config),
            )
        }

        // Surface-saturated N2 pressure on air: (1.01325 - 0.0493) * 0.7902
        const P_N2_SURFACE: f32 = 0.7617;

        fn surface_tissues() -> [TissueState; 16] {
            core::array::from_fn(|_| TissueState::new(P_N2_SURFACE, 0.0))
        }

        /// A surface-saturated diver has no deco obligation.
        #[test]
        fn plan_returns_no_stops_for_surface_saturated_tissues() {
            // Arrange
            let mut planner = planner_with(&DiveConfig::DEFAULT);

            // Act
            let schedule = planner.plan(&surface_tissues(), &Gas::AIR, P_SURFACE);

            // Assert
            assert!(schedule.stops.is_empty());
        }

        /// A heavily loaded diver requires at least one stop.
        #[test]
        fn plan_returns_stops_for_heavily_loaded_tissues() {
            // Arrange — tissues saturated at 40 m (p_n2 ≈ 3.0 bar)
            let mut planner = planner_with(&DiveConfig::DEFAULT);
            let deep_tissues = core::array::from_fn(|_| TissueState::new(3.0, 0.0));

            // Act
            let schedule = planner.plan(&deep_tissues, &Gas::AIR, 5.0);

            // Assert
            assert!(!schedule.stops.is_empty());
        }

        /// Stops must be ordered deepest first (descending depth).
        #[test]
        fn plan_stops_are_ordered_deepest_first() {
            // Arrange
            let mut planner = planner_with(&DiveConfig::DEFAULT);
            let deep_tissues = core::array::from_fn(|_| TissueState::new(3.0, 0.0));

            // Act
            let schedule = planner.plan(&deep_tissues, &Gas::AIR, 5.0);

            // Assert
            for window in schedule.stops.windows(2) {
                assert!(
                    window[0].depth_m >= window[1].depth_m,
                    "stops not in descending order: {} then {}",
                    window[0].depth_m,
                    window[1].depth_m,
                );
            }
        }

        /// A more conservative GF (lower gf_high) must produce equal or more deco time.
        #[test]
        fn plan_more_conservative_gf_gives_equal_or_more_deco_time() {
            // Arrange — each planner constructed with a different GF config
            let mut conservative_planner = planner_with(&DiveConfig {
                gf_low: 0.35,
                gf_high: 0.70,
            });
            let mut liberal_planner = planner_with(&DiveConfig {
                gf_low: 0.45,
                gf_high: 0.85,
            });
            let deep_tissues = core::array::from_fn(|_| TissueState::new(3.0, 0.0));

            // Act
            let conservative = conservative_planner.plan(&deep_tissues, &Gas::AIR, 5.0);
            let liberal = liberal_planner.plan(&deep_tissues, &Gas::AIR, 5.0);

            let conservative_total: u32 = conservative.stops.iter().map(|s| s.time_seconds).sum();
            let liberal_total: u32 = liberal.stops.iter().map(|s| s.time_seconds).sum();

            // Assert
            assert!(conservative_total >= liberal_total);
        }
    }
}
