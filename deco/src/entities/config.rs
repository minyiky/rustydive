//! Environment configuration.
//!
//! Physical constants that describe the dive environment. These values are
//! fixed at compile time but will eventually be sourced from sensor or user
//! configuration input.

/// User-configurable dive settings.
///
/// Passed into algorithm constructors at setup time. Will eventually be
/// loaded from non-volatile memory on device boot.
#[derive(Clone, Copy, Debug)]
pub struct DiveConfig {
    /// Gradient factor at the deepest stop (0.0–1.0).
    pub gf_low: f32,
    /// Gradient factor at the surface (0.0–1.0).
    pub gf_high: f32,
}

impl DiveConfig {
    /// Conservative recreational default: 45/85.
    pub const DEFAULT: Self = Self {
        gf_low: 0.45,
        gf_high: 0.85,
    };
}

/// Standard atmospheric pressure at the surface in bar.
///
/// Used as the reference point for all decompression ceiling comparisons.
/// Will be replaced by a live barometric sensor reading in a future revision.
pub const P_SURFACE: f32 = 1.01325;

/// Pressure increase per metre of depth in bar (salt water).
///
/// Salt water: 0.09985 bar/m. Fresh water: 0.1 bar/m.
/// Will become a dive site configuration parameter in a future revision.
pub const METRES_TO_BAR: f32 = 0.09985;

/// Maximum safe ascent rate in metres per minute.
///
/// 10 m/min is the standard recreational and technical default.
/// Will become a user-configurable setting in a future revision.
pub const ASCENT_RATE_M_PER_MIN: f32 = 10.0;

/// Converts a depth in metres to absolute ambient pressure in bar.
pub fn depth_to_p_amb(m: f32) -> f32 {
    P_SURFACE + m * METRES_TO_BAR
}

/// Converts a pressure difference in bar to a distance in metres.
pub fn bar_delta_to_metres(delta: f32) -> f32 {
    delta / METRES_TO_BAR
}
