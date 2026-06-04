use crate::orbital_parameters::OrbitalParameters;
use crate::tle_data::TleData;

use std::error::Error;

pub fn parse_tle(
    tle: &TleData,
) -> Result<OrbitalParameters, Box<dyn Error>> {
    let params = OrbitalParameters {
        norad_id: tle.line2[2..7].trim().parse::<u32>()?,
        inclination: tle.line2[8..16].trim().parse::<f64>()?,
        eccentricity: format!("0.{}", &tle.line2[26..33])
            .parse::<f64>()?,
        mean_motion: tle.line2[52..63].trim().parse::<f64>()?,
    };

    Ok(params)
}