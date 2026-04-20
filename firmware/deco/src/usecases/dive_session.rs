//! Dive session orchestrator.
//!
//! [`DiveSession`] is the central use case. It holds the live tissue state,
//! applies time-step updates from the pressure sensor, and exposes the
//! decompression outputs (ceiling, NDL, deco schedule) to the adaptor layer.
//!
//! Gradient factor state is owned entirely by the [`DecoPlanner`] implementation,
//! making it the single source of truth for GF interpolation across the dive.

use crate::entities::{DecoSchedule, DiveConfig, DiveStatus, Gas, TissueState};
use crate::usecases::ports::{DecoPlanner, NdlCalculator, TissueLoader};

/// Orchestrates a single dive using injected algorithm implementations.
///
/// Type parameters allow compile-time injection (static dispatch, zero overhead):
/// - `L` — tissue loader (Schreiner / Haldane equations)
/// - `N` — NDL calculator (binary search)
/// - `D` — deco planner (simulated ascent, owns GF state)
pub struct DiveSession<L, N, D>
where
    L: TissueLoader,
    N: NdlCalculator,
    D: DecoPlanner,
{
    /// Current inert gas loads across all 16 tissue compartments.
    tissues: [TissueState; 16],

    loader: L,
    ndl_calc: N,
    deco_planner: D,
}

impl<L, N, D> DiveSession<L, N, D>
where
    L: TissueLoader,
    N: NdlCalculator,
    D: DecoPlanner,
{
    /// Creates a new dive session.
    ///
    /// # Arguments
    /// * `tissues` - initial tissue state (restored from NVM)
    /// * `config` - dive configuration — forwarded to sub-components at construction
    /// * `loader` - tissue loading implementation
    /// * `ndl_calc` - NDL calculation implementation
    /// * `deco_planner` - deco schedule implementation (owns GF state)
    pub fn new(
        tissues: [TissueState; 16],
        _config: &DiveConfig,
        loader: L,
        ndl_calc: N,
        deco_planner: D,
    ) -> Self {
        Self { tissues, loader, ndl_calc, deco_planner }
    }

    /// Advances the dive by one time step.
    ///
    /// Called every second (or at whatever interval the pressure sensor fires).
    /// Updates all 16 tissue compartments.
    ///
    /// # Arguments
    /// * `gas` - gas currently being breathed
    /// * `_p_start` - ambient pressure at the start of the interval (bar)
    /// * `p_end` - ambient pressure at the end of the interval (bar)
    /// * `dt_minutes` - length of the time step in minutes
    pub fn update(&mut self, gas: &Gas, _p_start: f32, p_end: f32, dt_minutes: f32) {
        self.tissues = self.loader.load(self.tissues, gas, p_end, dt_minutes);
    }

    /// Returns the current safe ascent ceiling in bar.
    ///
    /// Delegates to the deco planner, which owns the GF state.
    pub fn ceiling(&self, p_amb: f32) -> f32 {
        self.deco_planner.ceiling(&self.tissues, p_amb)
    }

    /// Returns the current decompression status.
    pub fn status(&self, gas: &Gas, p_amb: f32) -> DiveStatus {
        self.ndl_calc.ndl(&self.tissues, gas, p_amb)
    }

    /// Returns the full decompression schedule for a safe ascent.
    pub fn deco_schedule(&mut self, gas: &Gas, p_amb: f32) -> DecoSchedule {
        self.deco_planner.plan(&self.tissues, gas, p_amb)
    }

    /// Returns the current tissue state (for persisting to NVM).
    pub fn tissues(&self) -> &[TissueState; 16] {
        &self.tissues
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{DecoStop, DiveConfig, Gas, TissueState};
    use approx::assert_relative_eq;
    use mockall::mock;

    const EPS: f32 = 1e-4;
    use crate::entities::P_SURFACE;

    // ── Mocks ────────────────────────────────────────────────────────────────

    mock! {
        Loader {}
        impl TissueLoader for Loader {
            fn load(
                &self,
                tissues: [TissueState; 16],
                gas: &Gas,
                p_amb: f32,
                dt_minutes: f32,
            ) -> [TissueState; 16];
            fn load_ascent(
                &self,
                tissues: [TissueState; 16],
                gas: &Gas,
                p_start: f32,
                p_end: f32,
                dt_minutes: f32,
            ) -> [TissueState; 16];
        }
    }

    mock! {
        Ndl {}
        impl NdlCalculator for Ndl {
            fn ndl(
                &self,
                tissues: &[TissueState; 16],
                gas: &Gas,
                p_amb: f32,
            ) -> DiveStatus;
        }
    }

    mock! {
        Deco {}
        impl DecoPlanner for Deco {
            fn ceiling(&self, tissues: &[TissueState; 16], p_amb: f32) -> f32;
            fn plan(
                &mut self,
                tissues: &[TissueState; 16],
                gas: &Gas,
                p_amb: f32,
            ) -> DecoSchedule;
        }
    }

    // ── Helpers ──────────────────────────────────────────────────────────────

    fn surface_tissues() -> [TissueState; 16] {
        core::array::from_fn(|_| TissueState::new(0.7517, 0.0))
    }

    fn make_session(
        loader: MockLoader,
        ndl: MockNdl,
        deco: MockDeco,
    ) -> DiveSession<MockLoader, MockNdl, MockDeco> {
        DiveSession::new(surface_tissues(), &DiveConfig::DEFAULT, loader, ndl, deco)
    }

    // ── Tests ─────────────────────────────────────────────────────────────────

    #[test]
    fn update_delegates_to_loader() {
        // Arrange
        let updated = core::array::from_fn(|_| TissueState::new(0.80, 0.0));
        let mut loader = MockLoader::new();
        loader.expect_load()
            .once()
            .return_const(updated);

        let mut session = make_session(loader, MockNdl::new(), MockDeco::new());

        // Act
        session.update(&Gas::AIR, P_SURFACE, P_SURFACE, 1.0 / 60.0);

        // Assert — tissues were replaced with the loader's output
        assert_relative_eq!(session.tissues()[0].p_n2, 0.80, epsilon = EPS);
    }

    #[test]
    fn ceiling_delegates_to_deco_planner() {
        // Arrange
        let mut deco_mock = MockDeco::new();
        deco_mock.expect_ceiling()
            .once()
            .return_const(2.5_f32);

        let session = make_session(MockLoader::new(), MockNdl::new(), deco_mock);

        // Act
        let c = session.ceiling(P_SURFACE);

        // Assert
        assert_relative_eq!(c, 2.5, epsilon = EPS);
    }

    #[test]
    fn status_delegates_to_ndl_calculator() {
        // Arrange
        let mut ndl_mock = MockNdl::new();
        ndl_mock.expect_ndl()
            .once()
            .return_const(DiveStatus::Ndl(30));

        let session = make_session(MockLoader::new(), ndl_mock, MockDeco::new());

        // Act
        let result = session.status(&Gas::AIR, P_SURFACE);

        // Assert
        assert_eq!(result, DiveStatus::Ndl(30));
    }

    #[test]
    fn deco_schedule_delegates_to_deco_planner() {
        // Arrange
        let mut deco_mock = MockDeco::new();
        deco_mock.expect_plan()
            .once()
            .return_once(|_, _, _| {
                let mut s = DecoSchedule::empty();
                s.stops.push(DecoStop::new(6.0, 180)).ok();
                s
            });

        let mut session = make_session(MockLoader::new(), MockNdl::new(), deco_mock);

        // Act
        let schedule = session.deco_schedule(&Gas::AIR, P_SURFACE);

        // Assert
        assert_eq!(schedule.stops.len(), 1);
        assert_eq!(schedule.stops[0], DecoStop::new(6.0, 180));
    }
}
