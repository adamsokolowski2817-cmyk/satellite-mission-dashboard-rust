use crate::orbit_propagator::{
    calculate_current_position,
    predict_orbit,
};
use crate::tle_data::TleData;

use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
    Json,
    Router,
};

use serde_json::json;
use std::error::Error;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use tower_http::cors::{Any, CorsLayer};

pub async fn start_server(
    tle_data: Arc<TleData>,
) -> Result<(), Box<dyn Error>> {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/health", get(health))
        .route("/dashboard", get(dashboard))
        .route("/telemetry/current", get(current_telemetry))
        .route("/telemetry/orbit", get(orbit_telemetry))
        .with_state(tle_data)
        .layer(cors);

    println!("\nTelemetry server started:");
    println!("http://localhost:8090/health");
    println!("http://localhost:8090/telemetry/current");
    println!("http://localhost:8090/telemetry/orbit");
    println!("http://localhost:8090/dashboard");

    let listener =
        tokio::net::TcpListener::bind("0.0.0.0:8090")
            .await?;

    axum::serve(listener, app)
        .await?;

    Ok(())
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok"
    }))
}

async fn dashboard() -> impl IntoResponse {
    match tokio::fs::read_to_string("web/dashboard.html").await {
        Ok(content) => Html(content).into_response(),
        Err(_) => (
            StatusCode::NOT_FOUND,
            "dashboard.html not found",
        ).into_response(),
    }
}

async fn current_telemetry(
    State(tle_data): State<Arc<TleData>>,
) -> impl IntoResponse {
    match calculate_current_position(&tle_data) {
        Ok(position) => {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();

            Json(json!({
                "satellite": tle_data.name,
                "latitude": position.latitude,
                "longitude": position.longitude,
                "altitude_km": position.altitude_km,
                "velocity_km_s": position.velocity_km_s,
                "source": "CelesTrak",
                "timestamp": timestamp
            }))
                .into_response()
        }

        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to calculate position: {error}"),
        )
            .into_response(),
    }
}

async fn orbit_telemetry(
    State(tle_data): State<Arc<TleData>>,
) -> impl IntoResponse {
    match predict_orbit(&tle_data, 120, 2) {
        Ok(orbit) => {
            let orbit_json: Vec<_> = orbit
                .into_iter()
                .map(|point| {
                    json!({
                        "latitude": point.latitude,
                        "longitude": point.longitude,
                        "altitude_km": point.altitude_km
                    })
                })
                .collect();

            Json(orbit_json).into_response()
        }

        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to predict orbit: {error}"),
        )
            .into_response(),
    }
}