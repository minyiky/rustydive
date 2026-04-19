//! Adaptor layer — HAL trait definitions.
//!
//! [`hal`] defines the seam between the dive algorithm (use-cases layer) and
//! the physical hardware (pressure sensor, gas selector, clock, display).
//! Concrete platform implementations live outside this crate and depend on it
//! as a library.

pub mod hal;
