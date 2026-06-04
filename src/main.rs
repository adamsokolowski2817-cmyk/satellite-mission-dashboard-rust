mod tle_data;
mod tle_loader;
mod tle_downloader;
mod orbital_parameters;
mod tle_parser;

mod orbit_propagator;
mod position_data;

mod json_exporter;
mod telemetry_server;


use std::sync::Arc;
use telemetry_server::start_server;
use json_exporter::export_parameters;
use tle_parser::parse_tle;
use tle_loader::load_from_file;
use tle_downloader::download_tle_by_norad_id;
use orbit_propagator::calculate_current_position;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    download_tle_by_norad_id(
        25544,
        "data/current.tle"
    ).await?;

    let tle = load_from_file(
        "data/current.tle"
    )?;

    let params = parse_tle(&tle)?;

    export_parameters(
        &tle.name,
        &params,
        "data/current.json",
    )?;

    let position = calculate_current_position(&tle)?;

    println!("\nCurrent position:");
    println!("Latitude: {} deg", position.latitude);
    println!("Longitude: {} deg", position.longitude);
    println!("Altitude: {} km", position.altitude_km);
    println!("Velocity: {} km/s", position.velocity_km_s);

    println!("NORAD ID: {}", params.norad_id);
    println!("Inclination: {}", params.inclination);
    println!("Eccentricity: {}", params.eccentricity);
    println!("Mean motion: {}", params.mean_motion);

    println!("Satellite: {}", tle.name);
    println!("Line 1: {}", tle.line1);
    println!("Line 2: {}", tle.line2);


    start_server(
        Arc::new(tle),
    ).await?;

    Ok(())
}


// mod tle_data;
// mod orbital_parameters;
// mod position_data;
// mod tle_downloader;
// mod tle_loader;
// mod tle_parser;
// mod json_exporter;
// mod orbit_propagator;
// mod telemetry_server;
// mod telemetry_point;
//
// use std::error::Error;
// use std::sync::Arc;
//
// use tle_downloader::download_tle_by_norad_id;
// use tle_loader::load_from_file;
// use tle_parser::parse_tle;
// use json_exporter::export_parameters;
// use orbit_propagator::calculate_current_position;
// use telemetry_server::start_server;
//
// #[tokio::main]
// async fn main() -> Result<(), Box<dyn Error>> {
//     let norad_id: u32 = std::env::args()
//         .nth(1)
//         .unwrap_or_else(|| "25544".to_string())
//         .parse()?;
//
//     download_tle_by_norad_id(norad_id, "data/current.tle").await?;
//
//     let tle = load_from_file("data/current.tle")?;
//
//     let params = parse_tle(&tle)?;
//
//     export_parameters(
//         &tle.name,
//         &params,
//         "data/current.json",
//     )?;
//
//     let position = calculate_current_position(&tle)?;
//
//     println!("Satellite Mission Dashboard\n");
//
//     println!("Satellite: {}\n", tle.name);
//
//     println!("NORAD ID: {}", params.norad_id);
//     println!("Inclination: {} deg", params.inclination);
//     println!("Eccentricity: {}", params.eccentricity);
//     println!("Mean motion: {} rev/day", params.mean_motion);
//
//     println!("\nJSON exported to data/current.json");
//
//     println!("\nCurrent position:");
//     println!("Latitude: {} deg", position.latitude);
//     println!("Longitude: {} deg", position.longitude);
//     println!("Altitude: {} km", position.altitude_km);
//
//     start_server(Arc::new(tle)).await?;
//
//     Ok(())
// }
