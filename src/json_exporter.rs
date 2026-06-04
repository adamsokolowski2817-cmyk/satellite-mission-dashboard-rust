use crate::orbital_parameters::OrbitalParameters;

use serde_json::json;
use std::error::Error;
use std::fs;

pub fn export_parameters(
    satellite_name: &str,
    params: &OrbitalParameters,
    output_path: &str,
) -> Result<(), Box<dyn Error>> {

    let json_data = json!({
        "name": satellite_name,
        "norad_id": params.norad_id,
        "inclination": params.inclination,
        "eccentricity": params.eccentricity,
        "mean_motion": params.mean_motion
    });

    let pretty_json =
        serde_json::to_string_pretty(&json_data)?;

    fs::write(
        output_path,
        pretty_json,
    )?;

    Ok(())
}