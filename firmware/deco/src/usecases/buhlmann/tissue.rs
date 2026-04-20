//! Buhlmann tissue loader — implements [`TissueLoader`] using the Haldane
//! equation for constant-depth time steps.
//!
//! Called every second from the real-time sensor loop. At that resolution
//! the pressure change per step is small enough that Haldane is accurate.
//! Schreiner (linear pressure change) is reserved for the deco planner's
//! simulated ascent segments where larger steps are used.

use super::constants::{
    EXP_10S_HE, EXP_10S_N2, EXP_1MIN_HE, EXP_1MIN_N2, EXP_1S_HE, EXP_1S_N2, EXP_2MIN_HE,
    EXP_2MIN_N2, EXP_3M_ASCENT_HE, EXP_3M_ASCENT_N2, K_HE, K_N2,
};
use crate::entities::{Gas, TissueState};
use crate::usecases::TissueLoader;

use libm::expf;

pub struct BuhlmannTissueLoader;

impl TissueLoader for BuhlmannTissueLoader {
    /// Updates all 16 compartments using the ambient pressure at the end of
    /// the interval (`p_amb`) as the constant depth for the Haldane equation.
    fn load(
        &self,
        tissues: [TissueState; 16],
        gas: &Gas,
        p_amb: f32,
        dt_minutes: f32,
    ) -> [TissueState; 16] {
        let p_alv_n2 = gas.p_alv_n2(p_amb);
        let p_alv_he = gas.p_alv_he(p_amb);
        core::array::from_fn(|i| {
            TissueState::new(
                haldane(tissues[i].p_n2, p_alv_n2, K_N2[i], dt_minutes),
                haldane(tissues[i].p_he, p_alv_he, K_HE[i], dt_minutes),
            )
        })
    }

    /// Optimised 1-second tissue update using pre-computed decay factors.
    ///
    /// Equivalent to `load(tissues, gas, p_amb, 1.0 / 60.0)` but replaces all
    /// 32 `expf` calls with table lookups. Use this in the real-time sensor loop.
    fn load_1s(&self, tissues: [TissueState; 16], gas: &Gas, p_amb: f32) -> [TissueState; 16] {
        let p_alv_n2 = gas.p_alv_n2(p_amb);
        let p_alv_he = gas.p_alv_he(p_amb);
        core::array::from_fn(|i| {
            TissueState::new(
                p_alv_n2 + (tissues[i].p_n2 - p_alv_n2) * EXP_1S_N2[i],
                p_alv_he + (tissues[i].p_he - p_alv_he) * EXP_1S_HE[i],
            )
        })
    }

    fn load_1min(&self, tissues: [TissueState; 16], gas: &Gas, p_amb: f32) -> [TissueState; 16] {
        let p_alv_n2 = gas.p_alv_n2(p_amb);
        let p_alv_he = gas.p_alv_he(p_amb);
        core::array::from_fn(|i| {
            TissueState::new(
                p_alv_n2 + (tissues[i].p_n2 - p_alv_n2) * EXP_1MIN_N2[i],
                p_alv_he + (tissues[i].p_he - p_alv_he) * EXP_1MIN_HE[i],
            )
        })
    }

    fn load_2min(&self, tissues: [TissueState; 16], gas: &Gas, p_amb: f32) -> [TissueState; 16] {
        let p_alv_n2 = gas.p_alv_n2(p_amb);
        let p_alv_he = gas.p_alv_he(p_amb);
        core::array::from_fn(|i| {
            TissueState::new(
                p_alv_n2 + (tissues[i].p_n2 - p_alv_n2) * EXP_2MIN_N2[i],
                p_alv_he + (tissues[i].p_he - p_alv_he) * EXP_2MIN_HE[i],
            )
        })
    }

    fn load_10s(&self, tissues: [TissueState; 16], gas: &Gas, p_amb: f32) -> [TissueState; 16] {
        let p_alv_n2 = gas.p_alv_n2(p_amb);
        let p_alv_he = gas.p_alv_he(p_amb);
        core::array::from_fn(|i| {
            TissueState::new(
                p_alv_n2 + (tissues[i].p_n2 - p_alv_n2) * EXP_10S_N2[i],
                p_alv_he + (tissues[i].p_he - p_alv_he) * EXP_10S_HE[i],
            )
        })
    }

    fn load_ascent_3m(
        &self,
        tissues: [TissueState; 16],
        gas: &Gas,
        p_start: f32,
        p_end: f32,
    ) -> [TissueState; 16] {
        let p_n2_start = gas.p_alv_n2(p_start);
        let p_he_start = gas.p_alv_he(p_start);
        let p_n2_end = gas.p_alv_n2(p_end);
        let p_he_end = gas.p_alv_he(p_end);
        let r_n2 = (p_n2_end - p_n2_start) / 0.3;
        let r_he = (p_he_end - p_he_start) / 0.3;
        core::array::from_fn(|i| {
            TissueState::new(
                schreiner_precomputed(
                    tissues[i].p_n2,
                    p_n2_start,
                    r_n2,
                    K_N2[i],
                    0.3,
                    EXP_3M_ASCENT_N2[i],
                ),
                schreiner_precomputed(
                    tissues[i].p_he,
                    p_he_start,
                    r_he,
                    K_HE[i],
                    0.3,
                    EXP_3M_ASCENT_HE[i],
                ),
            )
        })
    }

    fn load_ascent(
        &self,
        tissues: [TissueState; 16],
        gas: &Gas,
        p_start: f32,
        p_end: f32,
        dt_minutes: f32,
    ) -> [TissueState; 16] {
        // 1. Get initial partial pressures (Ensure these handle Water Vapor!)
        let p_n2_start = gas.p_alv_n2(p_start);
        let p_he_start = gas.p_alv_he(p_start);

        // 2. Get ending partial pressures
        let p_n2_end = gas.p_alv_n2(p_end);
        let p_he_end = gas.p_alv_he(p_end);

        // 3. Calculate rates per minute
        let r_n2 = (p_n2_end - p_n2_start) / dt_minutes;
        let r_he = (p_he_end - p_he_start) / dt_minutes;

        core::array::from_fn(|i| {
            TissueState::new(
                schreiner(tissues[i].p_n2, p_n2_start, r_n2, K_N2[i], dt_minutes),
                schreiner(tissues[i].p_he, p_he_start, r_he, K_HE[i], dt_minutes),
            )
        })
    }
}

/// Haldane equation — constant ambient pressure.
///
/// ```text
/// p_next = p_alv + (p_tissue - p_alv) * exp(-k * t)
/// ```
///
/// # Arguments
/// * `p_tissue` - current inert gas pressure in the compartment (bar)
/// * `p_alv`    - alveolar partial pressure of the inert gas (bar)
/// * `k`        - rate constant for this compartment (min⁻¹)
/// * `t`        - time step duration (minutes)
fn haldane(p_tissue: f32, p_alv: f32, k: f32, t: f32) -> f32 {
    p_alv + (p_tissue - p_alv) * expf(-t * k)
}

/// Schreiner equation — linearly changing ambient pressure (ascent or descent).
///
/// Used by the deco planner for simulated ascent segments where pressure
/// changes significantly enough that assuming constant depth would introduce error.
///
/// ```text
/// p_next = p_alv_start + r*(t - 1/k) - (p_alv_start - p_tissue - r/k) * exp(-k*t)
/// ```
///
/// # Arguments
/// * `p_tissue`    - current inert gas pressure in the compartment (bar)
/// * `p_alv_start` - alveolar partial pressure of the inert gas at segment start (bar)
/// * `r`           - rate of change of alveolar partial pressure (bar/min);
///                   negative for ascent, positive for descent
/// * `k`           - rate constant for this compartment (min⁻¹)
/// * `t`           - duration of the segment (minutes)
pub(super) fn schreiner(p_tissue: f32, p_alv_start: f32, r: f32, k: f32, t: f32) -> f32 {
    p_alv_start + r * (t - 1.0 / k) - (p_alv_start - p_tissue - r / k) * expf(-t * k)
}

/// Schreiner with a pre-computed `exp(-k * t)` value to avoid `expf` at runtime.
fn schreiner_precomputed(
    p_tissue: f32,
    p_alv_start: f32,
    r: f32,
    k: f32,
    t: f32,
    exp_kt: f32,
) -> f32 {
    p_alv_start + r * (t - 1.0 / k) - (p_alv_start - p_tissue - r / k) * exp_kt
}

// ─── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;
    use rstest::rstest;

    const EPS: f32 = 1e-4;

    // ── Haldane ──────────────────────────────────────────────────────────────

    #[rstest]
    #[case::equilibrium_at_large_t(0.0, 0.79, 1000.0, 0.79)]
    #[case::no_change_when_tissue_equals_alveolar(0.79, 0.79, 1.0, 0.79)]
    #[case::midpoint_after_single_halflife(0.0, 1.0, 5.0, 0.50)]
    fn haldane_test(
        #[case] p_tissue: f32,
        #[case] p_alv: f32,
        #[case] t: f32,
        #[case] expected: f32,
    ) {
        // Act
        let result = haldane(p_tissue, p_alv, K_N2[0], t);

        // Assert
        assert_relative_eq!(result, expected, epsilon = EPS);
    }

    // ── Schreiner ────────────────────────────────────────────────────────────

    /// When r=0 (constant depth), Schreiner must equal Haldane exactly.
    #[rstest]
    #[case::equilibrium_at_large_t(0.0, 0.79, 1000.0, 0.79)]
    #[case::no_change_when_tissue_equals_alveolar(0.79, 0.79, 1.0, 0.79)]
    #[case::midpoint_after_single_halflife(0.0, 1.0, 5.0, 0.50)]
    fn schreiner_with_zero_rate_matches_haldane(
        #[case] p_tissue: f32,
        #[case] p_alv: f32,
        #[case] t: f32,
        #[case] expected: f32,
    ) {
        // Act
        let result = schreiner(p_tissue, p_alv, 0.0, K_N2[0], t);

        // Assert
        assert_relative_eq!(result, expected, epsilon = EPS);
    }

    /// Descent (positive r) loads tissues faster than constant depth.
    #[test]
    fn schreiner_descent_loads_more_than_constant_depth() {
        // Arrange — tissue below alveolar, so both load; descent loads faster
        let p_tissue = 1.0;
        let p_alv_start = 2.0;
        let t = 5.0;

        // Act
        let constant = haldane(p_tissue, p_alv_start, K_N2[0], t);
        let descending = schreiner(p_tissue, p_alv_start, 0.1, K_N2[0], t);

        // Assert
        assert!(descending > constant);
    }

    /// Ascent (negative r) offgasses tissues faster than constant depth.
    #[test]
    fn schreiner_ascent_offgasses_more_than_constant_depth() {
        // Arrange — tissue above alveolar (loaded), ascending offgasses faster
        let p_tissue = 3.0;
        let p_alv_start = 2.0;
        let t = 5.0;

        // Act
        let constant = haldane(p_tissue, p_alv_start, K_N2[0], t);
        let ascending = schreiner(p_tissue, p_alv_start, -0.1, K_N2[0], t);

        // Assert
        assert!(ascending < constant);
    }

    // ── AscentLoader ─────────────────────────────────────────────────────────

    /// Ascending offgasses all compartments relative to a constant-depth step.
    #[test]
    fn load_ascent_offgasses_more_than_constant_depth() {
        // Arrange — tissues loaded at 30 m, compare ascending vs staying
        let loader = BuhlmannTissueLoader;
        let tissues = core::array::from_fn(|_| TissueState::new(3.0, 0.0));
        let p_start = 4.0; // 30 m
        let p_end = 3.0; // 20 m
        let dt = 3.0; // 3 min ascent

        // Act
        let ascending = loader.load_ascent(tissues, &Gas::AIR, p_start, p_end, dt);
        let constant = loader.load(tissues, &Gas::AIR, p_start, dt);

        // Assert — every compartment should have offgassed more when ascending
        for i in 0..16 {
            assert!(
                ascending[i].p_n2 < constant[i].p_n2,
                "compartment {i} should offgas more on ascent"
            );
        }
    }

    /// Fast compartments offgas more than slow ones during ascent.
    #[test]
    fn load_ascent_fast_compartments_offgas_more_than_slow() {
        // Arrange
        let loader = BuhlmannTissueLoader;
        let tissues = core::array::from_fn(|_| TissueState::new(3.0, 0.0));

        // Act
        let updated = loader.load_ascent(tissues, &Gas::AIR, 4.0, 3.0, 3.0);

        // Assert
        for i in 0..updated.len() - 1 {
            assert!(
                updated[i].p_n2 < updated[i + 1].p_n2,
                "compartment {i} should offgas more than compartment {}",
                i + 1
            );
        }
    }

    // ── TissueLoader ─────────────────────────────────────────────────────────

    #[test]
    fn load_1s_matches_load_with_1_over_60() {
        let loader = BuhlmannTissueLoader;
        let tissues = core::array::from_fn(|i| TissueState::new(i as f32 * 0.1 + 0.5, 0.0));
        let p_amb = 4.0_f32;

        let via_load = loader.load(tissues, &Gas::AIR, p_amb, 1.0 / 60.0);
        let via_load_1s = loader.load_1s(tissues, &Gas::AIR, p_amb);

        for i in 0..16 {
            assert_relative_eq!(via_load_1s[i].p_n2, via_load[i].p_n2, epsilon = 1e-6);
            assert_relative_eq!(via_load_1s[i].p_he, via_load[i].p_he, epsilon = 1e-6);
        }
    }

    #[test]
    fn load_updates_all_16_compartments() {
        let loader = BuhlmannTissueLoader;
        let tissues = core::array::from_fn(|_| TissueState::new(0.0, 0.0));
        let p_amb = 1.01325_f32;

        let updated = loader.load(tissues, &Gas::AIR, p_amb, 1.0);

        // Every compartment should have moved toward alveolar pressure
        for (i, t) in updated.iter().enumerate() {
            assert!(t.p_n2 > 0.0, "compartment {i} p_n2 did not increase");
        }
    }

    #[test]
    fn load_slow_compartment_moves_less_than_fast() {
        // Compartment 0 (fastest) should load more than compartment 15 (slowest)
        // in the same time step
        let loader = BuhlmannTissueLoader;
        let tissues = core::array::from_fn(|_| TissueState::new(0.0, 0.0));
        let p_amb = 4.0_f32; // ~30 m

        let updated = loader.load(tissues, &Gas::AIR, p_amb, 1.0);

        for i in 0..K_N2.len() - 1 {
            assert!(
                updated[i].p_n2 > updated[i + 1].p_n2,
                "fast compartment should load more than slow compartment"
            );
        }
    }
}
