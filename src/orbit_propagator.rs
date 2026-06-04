use crate::position_data::PositionData;
use crate::tle_data::TleData;

use chrono::{Duration, Utc};
use sgp4::{Constants, Elements};

use std::error::Error;
use std::f64::consts::PI;

pub fn calculate_current_position(
    tle_data: &TleData,
) -> Result<PositionData, Box<dyn Error>> {
    calculate_position_at_offset(tle_data, 0)
}

pub fn predict_orbit(
    tle_data: &TleData,
    points: usize,
    step_minutes: i64,
) -> Result<Vec<PositionData>, Box<dyn Error>> {
    let mut orbit = Vec::new();

    for i in 0..points {
        let offset_minutes = i as i64 * step_minutes;

        let position = calculate_position_at_offset(
            tle_data,
            offset_minutes,
        )?;

        orbit.push(position);
    }

    Ok(orbit)
}

fn calculate_position_at_offset(
    tle_data: &TleData,
    offset_minutes: i64,
) -> Result<PositionData, Box<dyn Error>> {
    let elements = Elements::from_tle(
        Some(tle_data.name.clone()),
        tle_data.line1.as_bytes(),
        tle_data.line2.as_bytes(),
    )?;

    let constants = Constants::from_elements(&elements)?;

    let datetime = Utc::now()
        .naive_utc()
        + Duration::minutes(offset_minutes);

    let minutes_since_epoch =
        elements.datetime_to_minutes_since_epoch(&datetime)?;

    let prediction =
        constants.propagate(minutes_since_epoch)?;

    let position = eci_to_position_data(
        prediction.position[0],
        prediction.position[1],
        prediction.position[2],
        prediction.velocity[0],
        prediction.velocity[1],
        prediction.velocity[2],
    );

    Ok(position)
}

fn eci_to_position_data(
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
) -> PositionData {
    let earth_radius_km = 6378.137;

    let r = (x * x + y * y + z * z).sqrt();

    let latitude = (z / r).asin() * 180.0 / PI;
    let longitude = y.atan2(x) * 180.0 / PI;

    let altitude_km = r - earth_radius_km;

    let velocity_km_s =
        (vx * vx + vy * vy + vz * vz).sqrt();

    PositionData {
        latitude,
        longitude,
        altitude_km,
        velocity_km_s,
    }
}