// Rust — src/controllers.rs — catalog and simulator HTTP handlers.
use crate::simulator;
use axum::{
    Json,
    body::Bytes,
    extract::rejection::BytesRejection,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::json;

pub async fn health() -> Json<serde_json::Value> {
    Json(json!({"ok":true,"service":"LearningIOT","runtime":"Laravel Rust 0.2.0"}))
}
fn catalog(body: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::CACHE_CONTROL, "public, s-maxage=3600"),
        ],
        body,
    )
        .into_response()
}
pub async fn slides() -> Response {
    catalog(include_str!("../resources/catalog/slides.json"))
}
pub async fn components() -> Response {
    catalog(include_str!("../resources/catalog/components.json"))
}
pub async fn projects() -> Response {
    catalog(include_str!("../resources/catalog/projects.json"))
}

pub async fn simulate(body: Result<Bytes, BytesRejection>) -> Response {
    let error =
        |status, message| (status, Json(json!({"ok":false,"error":message}))).into_response();
    let body = match body {
        Ok(body) if body.len() <= 64 * 1024 => body,
        Err(ref e) if e.status() != StatusCode::PAYLOAD_TOO_LARGE => {
            return error(StatusCode::BAD_REQUEST, "Data simulasi tidak valid.");
        }
        _ => {
            return error(
                StatusCode::PAYLOAD_TOO_LARGE,
                "Data simulasi terlalu besar.",
            );
        }
    };
    let req = match serde_json::from_slice::<simulator::SimRequest>(&body) {
        Ok(req) if req.valid() => req,
        Err(err) if err.is_syntax() || err.is_eof() => {
            return error(StatusCode::BAD_REQUEST, "Data simulasi harus berupa JSON.");
        }
        _ => return error(StatusCode::BAD_REQUEST, "Data simulasi tidak valid."),
    };
    let result = simulator::simulate(&req);
    let status = if result.ok {
        StatusCode::OK
    } else {
        StatusCode::UNPROCESSABLE_ENTITY
    };
    (status, Json(result)).into_response()
}
