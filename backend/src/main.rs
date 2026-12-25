use axum::{Json, Router, routing::get};
use serde::Serialize;
use std::collections::BTreeMap;

#[tokio::main]
async fn main() {
    let app = Router::new().route("/health", get(health_check));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Address already been used.");
    axum::serve(listener, app).await.unwrap();
}

#[derive(Serialize)]
struct Health {
    message: &'static str,
}

#[derive(Serialize)]
struct Inspect {
    method: String,
    path: String,
    query: BTreeMap<String, String>,
    headers: BTreeMap<String, String>,
}

async fn health_check() -> Json<Health> {
    Json(Health { message: "Ok" })
}
