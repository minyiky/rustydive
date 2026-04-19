//! Buhlmann ZHL-16B implementations of the use case port traits.
//!
//! Each sub-module implements one port trait from [`crate::usecases::ports`]:
//! - [`tissue`]  — [`TissueLoader`](crate::usecases::TissueLoader) via Schreiner / Haldane equations
//! - [`ceiling`] — [`CeilingCalculator`](crate::usecases::CeilingCalculator) via M-value + gradient factor
//! - [`ndl`]     — [`NdlCalculator`](crate::usecases::NdlCalculator) via binary search
//! - [`deco`]    — [`DecoPlanner`](crate::usecases::DecoPlanner) via simulated ascent
//! - [`gf`]      — [`GfCalculator`] shared gradient factor interpolation

pub mod ceiling;
pub mod constants;
pub mod deco;
pub mod gf;
pub mod ndl;
pub mod tissue;

pub use ceiling::BuhlmannCeiling;
pub use deco::BuhlmannDeco;
pub use gf::GfCalculator;
pub use ndl::BuhlmannNdl;
pub use tissue::BuhlmannTissueLoader;
