use axum::{
    Json, Router,
    extract::Query,
    http::{Method, Uri},
    routing::get,
};
use serde::Serialize;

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

#[derive(Serialize)]
struct Pair {
    name: String,
    value: String,
}

#[derive(Serialize)]
struct Inspect {
    method: String,
    path: String,
    query: Vec<Pair>,
}

#[derive(Serialize)]
struct Header {
    name: String,
    value: String,
    note: Option<&'static str>,
    hidden: bool,
}

async fn inspect(
    method: Method,
    uri: Uri,
    Query(pair): Query<Vec<(String, String)>>,
) -> Json<Inspect> {
    let queries = pair
        .into_iter()
        .map(|(n, v)| Pair { name: n, value: v })
        .collect();
    let response = Inspect {
        method: method.to_string(),
        path: uri.path().to_owned(),
        query: queries,
    };
    Json(response)
}

async fn health_check() -> Json<Health> {
    Json(Health {
        message: "Ok, I don't why do you need this message.",
    })
}
