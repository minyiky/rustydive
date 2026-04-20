pub mod config;
pub mod deco;
pub mod gas;
pub mod model;
pub mod tissue;

pub use config::{
    bar_delta_to_metres, depth_to_p_amb, DiveConfig, ASCENT_RATE_M_PER_MIN, METRES_TO_BAR,
    P_SURFACE,
};
pub use deco::{DecoSchedule, DecoStop, DiveStatus};
pub use gas::Gas;
pub use model::{CompartmentConfig, ZHL16C};
pub use tissue::TissueState;
