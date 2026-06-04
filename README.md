# Satellite Mission Dashboard

## Overview

Satellite Mission Dashboard is a Rust application for real-time satellite tracking and orbit visualization.

The system downloads current TLE (Two-Line Element) data from CelesTrak, propagates the orbit using the SGP4 model, exposes telemetry through a REST API, and visualizes the results using both a custom Leaflet dashboard and NASA Open MCT.

The project demonstrates the integration of orbital mechanics, backend development, telemetry processing, asynchronous programming, and modern visualization tools.

---

## Satellite Selection

The application supports tracking different satellites without recompilation.

By default, the program tracks the International Space Station (ISS), but any satellite with a valid NORAD Catalog ID can be selected at startup.

### Usage

Run the application with a NORAD ID as a command-line argument:

```bash
cargo run -- <NORAD_ID>
```

### Examples

ISS (ZARYA):

```bash
cargo run -- 25544
```

Hubble Space Telescope:

```bash
cargo run -- 20580
```

NOAA-19:

```bash
cargo run -- 33591
```

---

## Features

### Orbital Mechanics

* Automatic TLE download from CelesTrak
* TLE parsing
* SGP4 orbit propagation
* Real-time satellite position calculation
* Altitude and velocity computation
* Orbit prediction

### REST API

Available endpoints:

```text
GET /health
GET /telemetry/current
GET /telemetry/orbit
GET /dashboard
```

### Leaflet Dashboard

* Interactive world map
* Real-time satellite position tracking
* Predicted orbit visualization
* Live trail visualization
* Telemetry information panel

### Open MCT Integration

* Real-time telemetry streaming
* Altitude monitoring
* Velocity monitoring
* Latitude monitoring
* Longitude monitoring
* Custom telemetry dashboard

---

## Technology Stack

### Backend

* Rust
* Tokio
* Axum
* Reqwest
* Serde
* Serde JSON

### Orbital Mechanics

* SGP4

### Frontend

* Leaflet
* OpenStreetMap

### Mission Control Dashboard

* NASA Open MCT

---

## System Architecture

```text
CelesTrak TLE
      |
      v
 TLE Downloader
      |
      v
  TLE Parser
      |
      v
     SGP4
      |
      v
Telemetry Engine
      |
      v
 REST API
   /   \
  /     \
Leaflet  Open MCT
```

---

## Project Structure

```text
satellite-mission-dashboard-rust/
│
├── Cargo.toml
├── data/
│   ├── current.tle
│   └── current.json
│
├── web/
│   └── dashboard.html
│
├── openmct-client/
│   ├── index.html
│   ├── package.json
│   └── node_modules/
│
└── src/
    ├── main.rs
    ├── tle_data.rs
    ├── orbital_parameters.rs
    ├── position_data.rs
    ├── satellite.rs
    ├── telemetry_point.rs
    ├── tle_downloader.rs
    ├── tle_loader.rs
    ├── tle_parser.rs
    ├── orbit_propagator.rs
    ├── json_exporter.rs
    └── telemetry_server.rs
```

---

## Screenshots

### Mission Map

![Mission Map](dashboard-map.png)

### Open MCT Dashboard

![Open MCT](openmct.png)

---

## Installation

### Clone Repository

```bash
git clone https://github.com/YOUR_USERNAME/satellite-mission-dashboard-rust.git
cd satellite-mission-dashboard-rust
```

### Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Verify installation:

```bash
cargo --version
```

---

## Running the Backend

Build the project:

```bash
cargo build --release
```

Run:

```bash
cargo run -- 25544
```

The backend server will be available at:

```text
http://localhost:8090
```

Available endpoints:

```text
http://localhost:8090/health
http://localhost:8090/telemetry/current
http://localhost:8090/telemetry/orbit
http://localhost:8090/dashboard
```

---

## Running Open MCT

Open a second terminal:

```bash
cd openmct-client
npm install
npm start
```

Open MCT will be available at:

```text
http://localhost:8080
```

---

## Example Telemetry Output

```json
{
  "satellite": "ISS (ZARYA)",
  "latitude": 12.53,
  "longitude": -84.11,
  "altitude_km": 419.2,
  "velocity_km_s": 7.66,
  "source": "CelesTrak",
  "timestamp": 1780605000
}
```

---

## Future Improvements

* Multiple satellite support
* WebSocket telemetry streaming
* Ground station visibility prediction
* Pass prediction
* Telemetry recording and playback
* Docker deployment

---

## Author

Adam Sokołowski

AGH University of Science and Technology
Faculty of Computer Science
Computer Science (BSc)
