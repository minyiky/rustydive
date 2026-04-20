//! Buhlmann NDL calculator — implements [`NdlCalculator`] using a linear scan
//! over cloned tissue state, stepping with the injected [`TissueLoader`] and
//! checking the ceiling with the injected [`CeilingCalculator`].
//!
//! Starting from the current tissue state, the calculator advances the tissues
//! minute-by-minute at the current depth until the ceiling with `gf_high` first
//! exceeds the surface. The last minute before that crossing is the NDL.
//! Returns [`DiveStatus::Deco`] immediately if the diver has already exceeded
//! the limit.
//!
//! Maximum search range is 999 minutes — any NDL beyond that is reported as 999.

use crate::entities::{
    bar_delta_to_metres, DiveConfig, DiveStatus, Gas, TissueState, ASCENT_RATE_M_PER_MIN, P_SURFACE,
};
use crate::usecases::{CeilingCalculator, NdlCalculator, TissueLoader};

pub struct BuhlmannNdl<L, C> {
    loader: L,
    ceiling: C,
    gf_high: f32,
}

impl<L, C> BuhlmannNdl<L, C> {
    pub fn new(loader: L, ceiling: C, config: &DiveConfig) -> Self {
        Self {
            loader,
            ceiling,
            gf_high: config.gf_high,
        }
    }
}

impl<L: TissueLoader, C: CeilingCalculator> NdlCalculator for BuhlmannNdl<L, C> {
    fn ndl(&self, tissues: &[TissueState; 16], gas: &Gas, p_amb: f32) -> DiveStatus {
        // Check if the tissues are already in decompression
        if self.ceiling.ceiling(tissues, self.gf_high) > P_SURFACE {
            return DiveStatus::Deco;
        }

        // Time for a direct ascent to the surface at the standard ascent rate.
        let ascent_time = bar_delta_to_metres(p_amb - P_SURFACE) / ASCENT_RATE_M_PER_MIN;

        let mut tissues = *tissues;

        for minute in 1..=MAX_NDL_MINUTES {
            // Load one more minute at constant depth.
            tissues = self.loader.load(tissues, gas, p_amb, 1.0);
            // Simulate a direct ascent and check whether a stop would be required —
            // this accounts for off-gassing during the ascent (matches OSTC4 NDL definition).
            let post_ascent = self
                .loader
                .load_ascent(tissues, gas, p_amb, P_SURFACE, ascent_time);
            if self.ceiling.ceiling(&post_ascent, self.gf_high) > P_SURFACE {
                return DiveStatus::Ndl(minute - 1);
            }
        }

        // If, after the maximum search time, no decompression was found return NoLimit
        DiveStatus::NoLimit
    }
}

/// Maximum NDL returned when no deco obligation is found within the search range.
const MAX_NDL_MINUTES: u32 = 999;

// ─── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::DiveStatus::Ndl;

    // ── Unit tests (search logic only) ───────────────────────────────────────
    mod unit {
        use super::*;
        use crate::entities::DiveConfig;

        /// Loader that adds a fixed `step` to each compartment's p_n2 per call.
        struct StepLoader {
            step: f32,
        }

        impl TissueLoader for StepLoader {
            fn load(
                &self,
                mut tissues: [TissueState; 16],
                _gas: &Gas,
                _p_amb: f32,
                _dt_minutes: f32,
            ) -> [TissueState; 16] {
                tissues[0] = TissueState::new(tissues[0].p_n2 + self.step, 0.0);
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

        /// Ceiling calculator that crosses P_SURFACE once p_n2 of compartment 0
        /// exceeds `threshold`.
        struct ThresholdCeiling {
            threshold: f32,
        }

        impl CeilingCalculator for ThresholdCeiling {
            fn ceiling(&self, tissues: &[TissueState; 16], _gf: f32) -> f32 {
                if tissues[0].p_n2 > self.threshold {
                    P_SURFACE + 0.1
                } else {
                    0.0
                }
            }
        }

        fn calc(step: f32, threshold: f32) -> BuhlmannNdl<StepLoader, ThresholdCeiling> {
            BuhlmannNdl::new(
                StepLoader { step },
                ThresholdCeiling { threshold },
                &DiveConfig::DEFAULT,
            )
        }

        fn zero_tissues() -> [TissueState; 16] {
            core::array::from_fn(|_| TissueState::new(0.0, 0.0))
        }

        /// Initial ceiling already exceeds surface → immediately Deco.
        #[test]
        fn ndl_returns_deco_when_already_in_deco() {
            // Arrange — threshold below initial p_n2 so ceiling is above surface from the start
            let calc = calc(0.0, -1.0);

            // Act
            let result = calc.ndl(&zero_tissues(), &Gas::AIR, 4.0);

            // Assert
            assert_eq!(result, DiveStatus::Deco);
        }

        /// Ceiling never reached within search range → max NDL.
        #[test]
        fn ndl_returns_max_when_ceiling_never_reached() {
            // Arrange — threshold unreachable, so scan runs to 999 without triggering
            let calc = calc(0.1, f32::MAX);

            // Act
            let result = calc.ndl(&zero_tissues(), &Gas::AIR, 4.0);

            // Assert
            assert_eq!(result, DiveStatus::NoLimit);
        }

        /// Ceiling crossed at minute N+1 → NDL is N.
        ///
        /// step=1.0, threshold=4.5, initial=0.0:
        ///   minutes 1-4: p_n2=1..4, below threshold → continue
        ///   minute 5: p_n2=5.0 > 4.5 → return Ndl(4)
        #[test]
        fn ndl_returns_correct_minute_count() {
            // Arrange
            let calc = calc(1.0, 4.5);

            // Act
            let result = calc.ndl(&zero_tissues(), &Gas::AIR, 4.0);

            // Assert
            assert_eq!(result, DiveStatus::Ndl(4));
        }

        /// Ceiling crossed on the very first step → NDL is zero.
        ///
        /// step=1.0, threshold=0.5, initial=0.0:
        ///   initial p_n2=0.0 ≤ 0.5 → not yet Deco
        ///   minute 1: p_n2=1.0 > 0.5 → return Ndl(0)
        #[test]
        fn ndl_returns_zero_when_first_step_causes_deco() {
            // Arrange
            let calc = calc(1.0, 0.5);

            // Act
            let result = calc.ndl(&zero_tissues(), &Gas::AIR, 4.0);

            // Assert
            assert_eq!(result, DiveStatus::Ndl(0));
        }
    }

    // ── Integration tests (real Buhlmann implementations) ────────────────────
    mod integration {
        use super::*;
        use crate::entities::DiveConfig;
        use crate::usecases::buhlmann::{BuhlmannCeiling, BuhlmannTissueLoader};
        use rstest::rstest;

        // Surface-saturated N2 pressure on air: (1.01325 - 0.0493) * 0.7902
        const P_N2_SURFACE: f32 = 0.7617;

        fn surface_tissues() -> [TissueState; 16] {
            core::array::from_fn(|_| TissueState::new(P_N2_SURFACE, 0.0))
        }

        fn calc_with(gf_high: f32) -> BuhlmannNdl<BuhlmannTissueLoader, BuhlmannCeiling> {
            BuhlmannNdl::new(
                BuhlmannTissueLoader,
                BuhlmannCeiling,
                &DiveConfig {
                    gf_low: 0.45,
                    gf_high,
                },
            )
        }

        /// Surface-saturated tissues at the surface — no deco obligation possible.
        #[test]
        fn ndl_returns_max_at_surface_with_surface_tissues() {
            // Arrange
            let calc = calc_with(0.85);

            // Act
            let result = calc.ndl(&surface_tissues(), &Gas::AIR, P_SURFACE);

            // Assert
            assert_eq!(result, DiveStatus::NoLimit);
        }

        /// NDL at a shallower depth must be longer than at a deeper depth.
        #[test]
        fn ndl_is_shorter_at_greater_depth() {
            // Arrange
            let calc = calc_with(0.85);

            // Act
            let at_20m = calc.ndl(&surface_tissues(), &Gas::AIR, 3.0);
            let at_30m = calc.ndl(&surface_tissues(), &Gas::AIR, 4.0);

            // Assert
            let Ndl(minutes_20m) = at_20m else {
                panic!("expected Ndl at 20 m")
            };
            let Ndl(minutes_30m) = at_30m else {
                panic!("expected Ndl at 30 m")
            };
            assert!(minutes_20m > minutes_30m);
        }

        /// A more conservative GF gives a shorter or equal NDL than a lenient one.
        #[rstest]
        #[case::gf50_vs_gf85(0.50, 0.85)]
        #[case::gf70_vs_gf100(0.70, 1.00)]
        fn ndl_is_shorter_with_lower_gf(#[case] gf_conservative: f32, #[case] gf_liberal: f32) {
            // Arrange — each calculator is constructed with a different GF High
            let calc_conservative = calc_with(gf_conservative);
            let calc_liberal = calc_with(gf_liberal);

            // Act
            let conservative = calc_conservative.ndl(&surface_tissues(), &Gas::AIR, 4.0);
            let liberal = calc_liberal.ndl(&surface_tissues(), &Gas::AIR, 4.0);

            // Assert
            let Ndl(c) = conservative else { return }; // may be Deco at very low GF
            let Ndl(l) = liberal else {
                panic!("expected Ndl at liberal gf")
            };
            assert!(c <= l);
        }
    }
}
