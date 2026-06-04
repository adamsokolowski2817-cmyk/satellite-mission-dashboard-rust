use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrbitalParameters {
    pub norad_id: u32,

    pub inclination: f64,
    pub eccentricity: f64,
    pub mean_motion: f64,
}