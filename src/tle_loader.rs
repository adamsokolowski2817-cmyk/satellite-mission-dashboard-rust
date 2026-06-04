use crate::tle_data::TleData;

use std::error::Error;
use std::fs;

pub fn load_from_file(
    path: &str,
) -> Result<TleData, Box<dyn Error>> {

    let content = fs::read_to_string(path)?;

    let mut lines = content.lines();

    let tle = TleData {
        name: lines.next().unwrap_or("").to_string(),
        line1: lines.next().unwrap_or("").to_string(),
        line2: lines.next().unwrap_or("").to_string(),
    };

    Ok(tle)
}