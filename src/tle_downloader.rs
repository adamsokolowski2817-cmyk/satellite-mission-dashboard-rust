use std::error::Error;
use std::fs::File;
use std::io::Write;

pub async fn download_tle_by_norad_id(
    norad_id: u32,
    output_path: &str,
) -> Result<(), Box<dyn Error>> {

    let url = format!(
        "https://celestrak.org/NORAD/elements/gp.php?CATNR={}&FORMAT=TLE",
        norad_id
    );

    let body = reqwest::get(&url)
        .await?
        .text()
        .await?;

    let mut file = File::create(output_path)?;

    for mut line in body.lines().map(String::from) {

        if line.starts_with("1 ") || line.starts_with("2 ") {
            if line.len() > 69 {
                line.truncate(69);
            }
        }

        writeln!(file, "{line}")?;
    }

    println!(
        "TLE downloaded for NORAD ID: {}",
        norad_id
    );

    Ok(())
}