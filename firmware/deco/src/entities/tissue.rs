//! Tissue compartment state entity.
//!
//! Holds the mutable per-compartment inert gas loads for a diver.
//! Paired by index with the immutable [`crate::entities::ZHL16C`] coefficient
//! table — state lives in RAM, coefficients live in flash.

/// Current inert gas load of a single tissue compartment.
///
/// This is mutable runtime state: restored from non-volatile memory on
/// power-on and updated on every time-step of the dive.
///
/// `Clone + Copy` gives value semantics (like a Go struct): cloning the full
/// `[TissueState; 16]` array is cheap and is how we snapshot state for NDL/deco
/// planning without affecting the live dive state.
#[derive(Clone, Copy, Debug)]
pub struct TissueState {
    /// Current N2 partial pressure in this compartment (bar).
    pub p_n2: f32,
    /// Current He partial pressure in this compartment (bar).
    pub p_he: f32,
}

impl TissueState {
    /// Creates a tissue state from stored partial pressures.
    ///
    /// Used to restore compartment loads from non-volatile memory on power-on.
    ///
    /// # Arguments
    /// * `p_n2` - nitrogen partial pressure in bar
    /// * `p_he` - helium partial pressure in bar
    pub fn new(p_n2: f32, p_he: f32) -> Self {
        Self { p_n2, p_he }
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;
    use rstest::rstest;

    const EPS: f32 = 1e-5;

    #[rstest]
    #[case::air(0.7517, 0.0)]
    #[case::ean32(0.68, 0.0)]
    #[case::tri35_20(0.35, 0.20)]
    fn new_stores_pressures(#[case] expected_p_n2: f32, #[case] expected_p_he: f32) {
        // Act
        let t = TissueState::new(expected_p_n2, expected_p_he);

        // Assert
        assert_relative_eq!(t.p_n2, expected_p_n2, epsilon = EPS);
        assert_relative_eq!(t.p_he, expected_p_he, epsilon = EPS);
    }

    #[test]
    fn tissue_state_is_copyable() {
        // Arrange
        let original = TissueState::new(0.7517, 0.0);

        // Act — mutate the copy
        let mut copy = original;
        copy.p_n2 = 999.0;

        // Assert — original is unchanged
        assert_relative_eq!(copy.p_n2, 999.0, epsilon = EPS);
        assert_relative_eq!(original.p_n2, 0.7517, epsilon = EPS);
    }
}
