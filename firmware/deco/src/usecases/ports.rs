//! Use case port traits (the "interfaces" in clean architecture).
//!
//! Each trait is a seam that allows the orchestrator to be tested in
//! isolation using mocks, and allows alternative implementations to be
//! swapped in without touching the use case layer.

use crate::entities::{DecoSchedule, DiveStatus, Gas, TissueState};

pub trait GradientFactorCalculator {
    /// Records a new deepest stop pressure.
    ///
    /// Only updates when `p` is deeper (higher pressure) than the current
    /// anchor — the first-stop anchor never moves shallower.
    fn record_stop(&mut self, p: f32);

    /// Returns the interpolated gradient factor at `p_amb`.
    ///
    /// * Before any stop: returns `gf_high`.
    /// * At or below the first stop: returns `gf_low`.
    /// * Between first stop and surface: linear interpolation.
    fn gf(&self, p_amb: f32) -> f32;

    fn gf_low(&self) -> f32;
    fn gf_high(&self) -> f32;
}

/// Loads inert gas into tissue compartments over a constant-depth time step.
///
/// Implementations apply the Haldane equation to each of the 16 compartments.
/// Used by the real-time sensor loop where pressure changes per step are small.
pub trait TissueLoader {
    /// Returns updated tissue states after `dt_minutes` at `p_amb` breathing `gas`.
    ///
    /// # Arguments
    /// * `tissues` - current state of all 16 compartments
    /// * `gas` - gas being breathed
    /// * `p_amb` - ambient pressure for the interval (bar)
    /// * `dt_minutes` - duration of the time step in minutes
    fn load(
        &self,
        tissues: [TissueState; 16],
        gas: &Gas,
        p_amb: f32,
        dt_minutes: f32,
    ) -> [TissueState; 16];

    /// Returns updated tissue states after ascending/descending from `p_start` to
    /// `p_end` over `dt_minutes` breathing `gas`.
    ///
    /// # Arguments
    /// * `tissues` - current state of all 16 compartments
    /// * `gas` - gas being breathed
    /// * `p_start` - ambient pressure at segment start (bar)
    /// * `p_end` - ambient pressure at segment end (bar)
    /// * `dt_minutes` - duration of the segment in minutes
    /// Optimised 1-second tissue update. Implementations may override this with
    /// pre-computed decay factors to eliminate `expf` calls from the hot path.
    fn load_1s(
        &self,
        tissues: [TissueState; 16],
        gas: &Gas,
        p_amb: f32,
    ) -> [TissueState; 16] {
        self.load(tissues, gas, p_amb, 1.0 / 60.0)
    }

    /// Optimised 1-minute tissue update for coarse deco stop stepping.
    fn load_1min(
        &self,
        tissues: [TissueState; 16],
        gas: &Gas,
        p_amb: f32,
    ) -> [TissueState; 16] {
        self.load(tissues, gas, p_amb, 1.0)
    }

    /// Optimised 2-minute tissue update for coarse deco stop stepping.
    fn load_2min(
        &self,
        tissues: [TissueState; 16],
        gas: &Gas,
        p_amb: f32,
    ) -> [TissueState; 16] {
        self.load(tissues, gas, p_amb, 2.0)
    }

    /// Optimised 10-second tissue update for deco stop increments.
    fn load_10s(
        &self,
        tissues: [TissueState; 16],
        gas: &Gas,
        p_amb: f32,
    ) -> [TissueState; 16] {
        self.load(tissues, gas, p_amb, 10.0 / 60.0)
    }

    /// Optimised Schreiner ascent for a 3 m step at 10 m/min (dt = 0.3 min).
    fn load_ascent_3m(
        &self,
        tissues: [TissueState; 16],
        gas: &Gas,
        p_start: f32,
        p_end: f32,
    ) -> [TissueState; 16] {
        self.load_ascent(tissues, gas, p_start, p_end, 0.3)
    }

    fn load_ascent(
        &self,
        tissues: [TissueState; 16],
        gas: &Gas,
        p_start: f32,
        p_end: f32,
        dt_minutes: f32,
    ) -> [TissueState; 16];
}

/// Calculates the minimum safe ascent ceiling from current tissue loads.
///
/// The ceiling is expressed as an ambient pressure in bar so callers can
/// convert to metres for any water density without this trait knowing about it.
pub trait CeilingCalculator {
    /// Returns the ceiling ambient pressure in bar.
    ///
    /// # Arguments
    /// * `tissues` - current state of all 16 compartments
    /// * `gf` - gradient factor to apply (0.0–1.0); interpolated by the
    ///   orchestrator between GF Low (first stop) and GF High (surface)
    fn ceiling(&self, tissues: &[TissueState; 16], gf: f32) -> f32;
}

/// Calculates the no-decompression limit at the current depth and gas.
pub trait NdlCalculator {
    /// Returns [`DiveStatus::Ndl`] with remaining minutes, or [`DiveStatus::Deco`]
    /// if the diver has already exceeded the limit.
    ///
    /// # Arguments
    /// * `tissues` - current state of all 16 compartments
    /// * `gas` - gas being breathed
    /// * `p_amb` - current ambient pressure (bar)
    fn ndl(&self, tissues: &[TissueState; 16], gas: &Gas, p_amb: f32) -> DiveStatus;
}

/// Plans the decompression schedule required for a safe ascent and provides
/// the current safe ascent ceiling.
///
/// Implementations own the gradient factor state, making them the single
/// source of truth for GF interpolation across the dive.
pub trait DecoPlanner {
    /// Returns the current safe ascent ceiling in bar.
    ///
    /// Uses the internally tracked GF state (first stop anchor) to interpolate
    /// the gradient factor at `p_amb`.
    ///
    /// # Arguments
    /// * `tissues` - current state of all 16 compartments
    /// * `p_amb` - current ambient pressure (bar)
    fn ceiling(&self, tissues: &[TissueState; 16], p_amb: f32) -> f32;

    /// Returns the sequence of stops needed to ascend safely to the surface.
    ///
    /// Updates the internal GF state with any newly discovered first stop.
    /// Returns an empty [`DecoSchedule`] if no stops are required.
    ///
    /// # Arguments
    /// * `tissues` - current state of all 16 compartments
    /// * `gas` - gas being breathed during the ascent
    /// * `p_amb` - current ambient pressure (bar)
    fn plan(&mut self, tissues: &[TissueState; 16], gas: &Gas, p_amb: f32) -> DecoSchedule;
}
