//! Hardware Abstraction Layer (HAL) port traits.
//!
//! These traits define the seam between the dive algorithm and physical
//! hardware. The core dive loop depends only on these traits — concrete
//! implementations (specific sensor drivers, display controllers, RTOS
//! timers) are swapped in at the application entry point without touching
//! the algorithm layer.

use crate::entities::{DecoSchedule, DiveStatus, Gas};

// ─── Inputs ──────────────────────────────────────────────────────────────────

/// Reads the current ambient pressure from the hardware pressure sensor.
///
/// Implementations translate raw ADC readings or I²C/SPI sensor registers
/// into an absolute pressure value in bar.
pub trait DepthSensor {
    /// Returns the current ambient pressure in bar.
    ///
    /// Salt water: depth_m ≈ (pressure_bar − 1.01325) / 0.09985
    fn pressure_bar(&self) -> f32;
}

/// Provides the gas currently being breathed by the diver.
///
/// For a single-gas dive computer this may return a fixed value; for a
/// multi-gas computer it tracks the active gas selected by the diver.
pub trait GasSource {
    /// Returns the gas currently selected for breathing.
    fn current_gas(&self) -> Gas;
}

/// Provides time deltas for each dive loop iteration.
///
/// Implementations wrap an RTOS tick counter, a hardware timer register,
/// or a monotonic clock, and return elapsed seconds since the previous call.
pub trait Clock {
    /// Returns the time elapsed since the previous call in seconds.
    ///
    /// On the first call the implementation should return the interval
    /// since initialisation (typically one tick period, e.g. 1 s for a
    /// 1 Hz loop).
    fn dt_seconds(&mut self) -> f32;
}

// ─── Output ──────────────────────────────────────────────────────────────────

/// Snapshot of dive state produced once per loop tick.
///
/// Passed to [`DiveDisplay::render`] so the display driver can update the
/// screen without pulling data from multiple sources.
pub struct DiveFrame<'a> {
    /// Current depth in metres.
    pub depth_m: f32,
    /// Elapsed dive time in seconds.
    pub elapsed_s: u32,
    /// Current decompression status — NDL remaining or deco obligation.
    pub status: DiveStatus,
    /// Safe ascent ceiling in metres; `None` while ceiling is at surface.
    pub ceiling_m: Option<f32>,
    /// Full decompression schedule ordered deepest-first.
    ///
    /// Empty when the diver is within NDL limits.
    pub schedule: &'a DecoSchedule,
}

/// Renders dive information to the diver.
///
/// Called once per loop tick after the algorithm outputs have been computed.
/// Implementations drive an e-paper display, LCD, OLED, or any other output
/// device.
pub trait DiveDisplay {
    /// Outputs the current dive state to the display hardware.
    fn render(&mut self, frame: &DiveFrame<'_>);
}
