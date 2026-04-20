//! Gradient factor interpolation for Buhlmann ZHL-16B.
//!
//! [`GfCalculator`] tracks the deepest deco stop seen and interpolates the
//! current gradient factor linearly between GF Low (at that stop) and GF High
//! (at the surface). Both [`DiveSession`] and the deco planner use this type
//! to avoid duplicating the interpolation logic.
//!
//! [`DiveSession`]: crate::usecases::DiveSession

use crate::entities::{DiveConfig, P_SURFACE};
use crate::usecases::GradientFactorCalculator;

/// Interpolates the active gradient factor as the diver ascends through a
/// decompression profile.
///
/// GF Low applies at the deepest stop first encountered; GF High applies at
/// the surface. Between those two anchors the GF rises linearly.
/// Before any stop has been recorded the calculator returns GF High (the diver
/// is still within NDL limits and the most conservative applicable GF at the
/// surface is the right value to use for ceiling checks).
#[derive(Clone, Copy, Debug)]
pub struct GfCalculator {
    gf_low: f32,
    gf_high: f32,
    /// Pressure of the deepest ceiling stop recorded so far (bar).
    /// `None` until the diver first enters decompression.
    p_first_stop: Option<f32>,
}

impl GfCalculator {
    /// Creates a new calculator with no stop recorded yet.
    pub fn new(config: &DiveConfig) -> Self {
        Self {
            gf_low: config.gf_low,
            gf_high: config.gf_high,
            p_first_stop: None,
        }
    }
}

impl GradientFactorCalculator for GfCalculator {
    /// Records a new deepest stop pressure.
    ///
    /// Only updates when `p` is deeper (higher pressure) than the current
    /// anchor — the first-stop anchor never moves shallower.
    fn record_stop(&mut self, p: f32) {
        match self.p_first_stop {
            None => self.p_first_stop = Some(p),
            Some(stored) if p > stored => self.p_first_stop = Some(p),
            _ => {}
        }
    }

    /// Returns the interpolated gradient factor at `p_amb`.
    ///
    /// * Before any stop: returns `gf_high`.
    /// * At or below the first stop: returns `gf_low`.
    /// * Between first stop and surface: linear interpolation.
    fn gf(&self, p_amb: f32) -> f32 {
        let Some(p_first) = self.p_first_stop else {
            return self.gf_high;
        };
        if p_amb >= p_first {
            return self.gf_low;
        }
        self.gf_low + (self.gf_high - self.gf_low) * (p_first - p_amb) / (p_first - P_SURFACE)
    }

    fn gf_low(&self) -> f32 {
        self.gf_low
    }

    fn gf_high(&self) -> f32 {
        self.gf_high
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::DiveConfig;
    use approx::assert_relative_eq;
    use rstest::rstest;

    const EPS: f32 = 1e-4;
    const GF_LOW: f32 = 0.30;
    const GF_HIGH: f32 = 0.85;
    const P_FIRST: f32 = 4.01325; // ~30 m
    const CONFIG: DiveConfig = DiveConfig {
        gf_low: GF_LOW,
        gf_high: GF_HIGH,
    };

    fn calc_with_stop() -> GfCalculator {
        let mut c = GfCalculator::new(&CONFIG);
        c.record_stop(P_FIRST);
        c
    }

    // ── current_gf ───────────────────────────────────────────────────────────

    #[rstest]
    #[case::no_stop_returns_gf_high(None, P_SURFACE, GF_HIGH)]
    #[case::at_first_stop_returns_gf_low(Some(P_FIRST), P_FIRST, GF_LOW)]
    #[case::below_first_stop_returns_gf_low(Some(P_FIRST), P_FIRST + 1.0, GF_LOW)]
    #[case::at_surface_returns_gf_high(Some(P_FIRST), P_SURFACE, GF_HIGH)]
    #[case::midway_interpolates(
        Some(P_FIRST),
        (P_FIRST + P_SURFACE) / 2.0,
        (GF_LOW + GF_HIGH) / 2.0
    )]
    fn current_gf_interpolates_correctly(
        #[case] p_first: Option<f32>,
        #[case] p_amb: f32,
        #[case] expected: f32,
    ) {
        // Arrange
        let mut calc = GfCalculator::new(&CONFIG);
        if let Some(p) = p_first {
            calc.record_stop(p);
        }

        // Act
        let gf = calc.gf(p_amb);

        // Assert
        assert_relative_eq!(gf, expected, epsilon = EPS);
    }

    // ── record_stop ───────────────────────────────────────────────────────────

    /// First call to record_stop sets the anchor.
    #[test]
    fn record_stop_sets_first_stop_when_none() {
        // Arrange
        let mut calc = GfCalculator::new(&CONFIG);

        // Act
        calc.record_stop(3.0);

        // Assert
        assert_eq!(calc.p_first_stop, Some(3.0));
    }

    /// A deeper stop (higher pressure) replaces the anchor.
    #[test]
    fn record_stop_updates_when_deeper() {
        // Arrange
        let mut calc = calc_with_stop(); // P_FIRST = 4.01325

        // Act
        calc.record_stop(P_FIRST + 1.0);

        // Assert
        assert_relative_eq!(calc.p_first_stop.unwrap(), P_FIRST + 1.0, epsilon = EPS);
    }

    /// A shallower stop (lower pressure) must not replace the anchor.
    #[test]
    fn record_stop_ignores_shallower_stop() {
        // Arrange
        let mut calc = calc_with_stop(); // P_FIRST = 4.01325

        // Act
        calc.record_stop(P_FIRST - 0.5);

        // Assert
        assert_relative_eq!(calc.p_first_stop.unwrap(), P_FIRST, epsilon = EPS);
    }
}
