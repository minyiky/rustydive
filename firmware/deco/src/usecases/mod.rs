//! Use case layer — business logic for dive decompression calculations.
//!
//! The orchestrator ([`dive_session::DiveSession`]) depends only on the port
//! traits defined in [`ports`]. Concrete implementations live in sub-packages
//! and are injected at construction time.

pub mod buhlmann;
pub mod dive_session;
pub mod ports;

pub use dive_session::DiveSession;
pub use ports::{
    CeilingCalculator, DecoPlanner, GradientFactorCalculator, NdlCalculator, TissueLoader,
};
