//! Decompression output entities.
//!
//! Pure data types returned by the use case layer — no logic lives here.

use heapless::Vec;

/// A single decompression stop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecoStop {
    /// Stop depth in metres.
    pub depth_m: f32,
    /// Time to spend at this stop in seconds.
    pub time_seconds: u32,
}

impl DecoStop {
    /// Creates a new deco stop.
    ///
    /// # Arguments
    /// * `depth_m` - stop depth in metres
    /// * `time_seconds` - required stop time in seconds
    pub fn new(depth_m: f32, time_seconds: u32) -> Self {
        Self {
            depth_m,
            time_seconds,
        }
    }
}

/// An ordered sequence of decompression stops, shallowest last.
///
/// Backed by a fixed-capacity stack array — no heap allocation required.
/// Capacity of 16 stops covers all practical decompression profiles.
pub struct DecoSchedule {
    /// Stops in order from deepest to shallowest.
    pub stops: Vec<DecoStop, 16>,
}

impl DecoSchedule {
    /// Creates an empty deco schedule (no stops — diver is within NDL).
    pub fn empty() -> Self {
        Self { stops: Vec::new() }
    }
}

/// The current decompression status of a diver.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DiveStatus {
    /// Diver is within no-decompression limits.
    /// Inner value is the remaining NDL time in minutes.
    Ndl(u32),
    /// No decompression obligation found within the calculator's search range.
    /// The diver has no practical NDL limit at this depth and tissue loading.
    NoLimit,
    /// Diver has exceeded the no-decompression limit and requires deco stops.
    Deco,
}

// ─── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deco_stop_stores_depth_and_time() {
        // Act
        let stop = DecoStop::new(6.0, 180);

        // Assert
        assert_eq!(stop.depth_m, 6.0);
        assert_eq!(stop.time_seconds, 180);
    }

    #[test]
    fn deco_schedule_empty_has_no_stops() {
        // Act
        let schedule = DecoSchedule::empty();

        // Assert
        assert!(schedule.stops.is_empty());
    }

    #[test]
    fn dive_status_ndl_holds_minutes() {
        // Act
        let status = DiveStatus::Ndl(42);

        // Assert
        assert_eq!(status, DiveStatus::Ndl(42));
    }

    #[test]
    fn dive_status_deco_is_not_ndl() {
        // Assert
        assert_ne!(DiveStatus::Deco, DiveStatus::Ndl(0));
    }
}
