use axum::{Json, Router, http::Uri, routing::get};
use serde::{Deserialize, Serialize};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/inspect", get(inspect));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Address already been used.");
    axum::serve(listener, app).await.unwrap();
}

#[derive(Serialize)]
struct Health {
    message: &'static str,
}

#[derive(Serialize, Deserialize)]
struct Inspect {
    method: String,
    path: String,
}

async fn inspect(uri: Uri) -> Json<Inspect> {
    let response = Inspect {
        method: "GET".to_string(),
        path: uri.path().to_owned(),
    };
    Json(response)
}

async fn health_check() -> Json<Health> {
    Json(Health {
        message: "Ok, I don't why do you need this message.",
    })
}
