//! Breathing gas entity.
//!
//! A `Gas` is defined solely by its inert gas fractions — oxygen is implicit
//! as the remainder. Only N2 and He matter for decompression calculations.

const WATER_VAPOUR_PRESSURE: f32 = 0.0493; // in bar (Schreiner 1971, matches OSTC4)

/// A breathing gas defined by its nitrogen and helium fractions.
///
/// Oxygen fraction is implicit: `f_o2 = 1.0 - f_n2 - f_he`.
/// Only inert gas fractions are stored because only they drive tissue loading.
pub struct Gas {
    /// Fraction of nitrogen (0.0–1.0).
    pub f_n2: f32,
    /// Fraction of helium (0.0–1.0).
    pub f_he: f32,
}

impl Gas {
    /// Standard air: 20.98% O2, 79.02% N2, 0% He.
    pub const AIR: Gas = Gas {
        f_n2: 0.7902,
        f_he: 0.0,
    };

    /// Creates a nitrox gas (O2/N2 blend, no helium).
    ///
    /// # Arguments
    /// * `f_o2` - oxygen fraction (e.g. `0.32` for EAN32)
    pub fn nitrox(f_o2: f32) -> Gas {
        Gas {
            f_n2: 1.0 - f_o2,
            f_he: 0.0,
        }
    }

    /// Creates a trimix gas (O2/He/N2 blend).
    ///
    /// # Arguments
    /// * `f_o2` - oxygen fraction
    /// * `f_he` - helium fraction
    pub fn trimix(f_o2: f32, f_he: f32) -> Gas {
        Gas {
            f_n2: 1.0 - f_o2 - f_he,
            f_he,
        }
    }

    /// Alveolar partial pressure of nitrogen at a given ambient pressure.
    ///
    /// Subtracts water vapour pressure before applying the N2 fraction,
    /// per the standard Buhlmann inspired-gas model.
    ///
    /// # Arguments
    /// * `p_amb` - ambient pressure in bar
    pub fn p_alv_n2(&self, p_amb: f32) -> f32 {
        (p_amb - WATER_VAPOUR_PRESSURE) * self.f_n2
    }

    /// Alveolar partial pressure of helium at a given ambient pressure.
    ///
    /// # Arguments
    /// * `p_amb` - ambient pressure in bar
    pub fn p_alv_he(&self, p_amb: f32) -> f32 {
        (p_amb - WATER_VAPOUR_PRESSURE) * self.f_he
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    const EPS: f32 = 1e-5;
    const WATER_VAPOUR_PRESSURE: f32 = 0.0493;

    #[test]
    fn air_constant_has_correct_fractions() {
        // Assert
        assert_relative_eq!(Gas::AIR.f_n2, 0.7902, epsilon = EPS);
        assert_relative_eq!(Gas::AIR.f_he, 0.0, epsilon = EPS);
    }

    #[test]
    fn nitrox_sets_n2_as_remainder_no_helium() {
        // Act
        let ean32 = Gas::nitrox(0.32);

        // Assert
        assert_relative_eq!(ean32.f_n2, 0.68, epsilon = EPS);
        assert_relative_eq!(ean32.f_he, 0.0, epsilon = EPS);
    }

    #[test]
    fn trimix_sets_correct_fractions() {
        // Act — 21/35 trimix: 21% O2, 35% He, 44% N2
        let tmx = Gas::trimix(0.21, 0.35);

        // Assert
        assert_relative_eq!(tmx.f_n2, 0.44, epsilon = EPS);
        assert_relative_eq!(tmx.f_he, 0.35, epsilon = EPS);
    }

    #[test]
    fn p_alv_n2_at_surface_with_air() {
        // Arrange
        let expected = (1.01325 - WATER_VAPOUR_PRESSURE) * 0.7902;

        // Assert
        assert_relative_eq!(Gas::AIR.p_alv_n2(1.01325), expected, epsilon = EPS);
    }

    #[test]
    fn p_alv_he_is_zero_for_air() {
        // Assert
        assert_relative_eq!(Gas::AIR.p_alv_he(1.01325), 0.0, epsilon = EPS);
    }

    #[test]
    fn p_alv_n2_scales_with_depth() {
        // Arrange — 30 m salt water: p_amb = 30 * 0.09985 + 1.01325
        let p_30m = 30.0_f32 * 0.09985 + 1.01325;
        let p_surface = 1.01325_f32;

        // Act
        let ratio = Gas::AIR.p_alv_n2(p_30m) / Gas::AIR.p_alv_n2(p_surface);

        // Assert
        let expected_ratio = (p_30m - WATER_VAPOUR_PRESSURE) / (p_surface - WATER_VAPOUR_PRESSURE);
        assert_relative_eq!(ratio, expected_ratio, epsilon = EPS);
    }
}
