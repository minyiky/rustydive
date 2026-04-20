//! Buhlmann ceiling calculator — implements [`CeilingCalculator`] using
//! ZHL-16C M-values with gradient factors.
//!
//! For each compartment the tolerated ceiling is:
//! ```text
//! p_total   = p_n2 + p_he
//! mixed_a   = (a_n2 * p_n2 + a_he * p_he) / p_total
//! mixed_b   = (b_n2 * p_n2 + b_he * p_he) / p_total
//! ceiling_i = (p_total - mixed_a * gf) / (gf / mixed_b + 1.0 - gf)
//! ```
//! The overall ceiling is the maximum across all 16 compartments.
//! When `p_total == 0` the N2 coefficients are used directly.

use crate::entities::{TissueState, ZHL16C};
use crate::usecases::CeilingCalculator;

pub struct BuhlmannCeiling;

impl CeilingCalculator for BuhlmannCeiling {
    fn ceiling(&self, tissues: &[TissueState; 16], gf: f32) -> f32 {
        tissues
            .iter()
            .enumerate()
            .map(|(i, t)| compartment_ceiling(t, i, gf))
            .fold(f32::NEG_INFINITY, f32::max)
    }
}

/// Returns the ceiling pressure (bar) for a single compartment.
fn compartment_ceiling(tissue: &TissueState, compartment_index: usize, gf: f32) -> f32 {
    let compartment = ZHL16C[compartment_index];
    let p_total = tissue.p_n2 + tissue.p_he;
    let (mixed_a, mixed_b) = if p_total == 0.0 {
        (compartment.a_n2, compartment.b_n2)
    } else {
        (
            (compartment.a_n2 * tissue.p_n2 + compartment.a_he * tissue.p_he) / p_total,
            (compartment.b_n2 * tissue.p_n2 + compartment.b_he * tissue.p_he) / p_total,
        )
    };
    (p_total - mixed_a * gf) / (gf / mixed_b + 1.0 - gf)
}

// ─── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::P_SURFACE;
    use approx::assert_relative_eq;
    use rstest::rstest;

    const EPS: f32 = 1e-3;
    const GF_ONE: f32 = 1.0;
    // (1.01325 - 0.0493) * 0.7902 — N2 pressure when surface-saturated on air
    const P_N2_SURFACE: f32 = 0.7617;

    // ── compartment_ceiling ───────────────────────────────────────────────────

    /// Compartment 0, surface-saturated on air — no deco obligation.
    #[test]
    fn compartment_ceiling_below_surface_when_surface_saturated() {
        // Arrange
        let tissue = TissueState::new(P_N2_SURFACE, 0.0);

        // Act
        let result = compartment_ceiling(&tissue, 0, GF_ONE);

        // Assert
        assert!(result <= P_SURFACE);
    }

    /// A more loaded compartment must require a deeper ceiling.
    #[test]
    fn compartment_ceiling_rises_with_tissue_loading() {
        // Arrange
        let lightly_loaded = TissueState::new(P_N2_SURFACE, 0.0);
        let heavily_loaded = TissueState::new(3.5, 0.0);

        // Act
        let c_light = compartment_ceiling(&lightly_loaded, 0, GF_ONE);
        let c_heavy = compartment_ceiling(&heavily_loaded, 0, GF_ONE);

        // Assert
        assert!(c_heavy > c_light);
    }

    /// Lower GF = more conservative = ceiling pressure must be higher (deeper).
    #[rstest]
    #[case::gf30_deeper_than_gf85(0.30, 0.85)]
    #[case::gf50_deeper_than_gf100(0.50, 1.00)]
    fn compartment_ceiling_lower_gf_gives_deeper_ceiling(
        #[case] gf_conservative: f32,
        #[case] gf_liberal: f32,
    ) {
        // Arrange
        let tissue = TissueState::new(3.5, 0.0);

        // Act
        let c_conservative = compartment_ceiling(&tissue, 0, gf_conservative);
        let c_liberal = compartment_ceiling(&tissue, 0, gf_liberal);

        // Assert
        assert!(c_conservative > c_liberal);
    }

    /// Adding helium to the tissue changes the ceiling vs pure N2 at the same total load.
    #[test]
    fn compartment_ceiling_differs_for_mixed_gas_vs_pure_n2_at_same_total_load() {
        // Arrange — same p_total (2.0 bar) with different N2/He split
        let pure_n2 = TissueState::new(2.0, 0.0);
        let mixed = TissueState::new(1.5, 0.5);

        // Act
        let c_n2 = compartment_ceiling(&pure_n2, 0, GF_ONE);
        let c_mix = compartment_ceiling(&mixed, 0, GF_ONE);

        // Assert
        assert!((c_n2 - c_mix).abs() > EPS);
    }

    /// p_total = 0 must not panic (divide-by-zero guard).
    #[test]
    fn compartment_ceiling_zero_tissues_do_not_panic() {
        // Arrange
        let tissue = TissueState::new(0.0, 0.0);

        // Act + Assert — must not panic
        let _ = compartment_ceiling(&tissue, 0, GF_ONE);
    }

    // ── BuhlmannCeiling (overall) ─────────────────────────────────────────────

    /// The most-loaded compartment determines the overall ceiling.
    #[test]
    fn overall_ceiling_equals_most_loaded_compartment() {
        // Arrange — only compartment 0 is heavily loaded
        let mut tissues = core::array::from_fn(|_| TissueState::new(P_N2_SURFACE, 0.0));
        tissues[0] = TissueState::new(3.5, 0.0);
        let calc = BuhlmannCeiling;

        // Act
        let overall = calc.ceiling(&tissues, GF_ONE);
        let comp0 = compartment_ceiling(&tissues[0], 0, GF_ONE);

        // Assert
        assert_relative_eq!(overall, comp0, epsilon = EPS);
    }

    /// A surface-saturated diver should have no decompression ceiling.
    #[test]
    fn overall_ceiling_below_surface_when_tissues_are_surface_saturated() {
        // Arrange
        let tissues = core::array::from_fn(|_| TissueState::new(P_N2_SURFACE, 0.0));
        let calc = BuhlmannCeiling;

        // Act
        let result = calc.ceiling(&tissues, GF_ONE);

        // Assert
        assert!(result <= P_SURFACE);
    }

    /// All-zero tissues must not panic.
    #[test]
    fn overall_ceiling_zero_tissues_do_not_panic() {
        // Arrange
        let tissues = core::array::from_fn(|_| TissueState::new(0.0, 0.0));
        let calc = BuhlmannCeiling;

        // Act + Assert — must not panic
        let _ = calc.ceiling(&tissues, GF_ONE);
    }
}
