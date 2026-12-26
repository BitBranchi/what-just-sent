use axum::{
    Json, Router,
    extract::Query,
    http::{HeaderMap, Method, Uri},
    routing::get,
};
use serde::Serialize;

const SENSITIVE_HEADERS: [&str; 6] = [
    "cookie",
    "authorization",
    "proxy-authorization",
    "forwarded",
    "x-forwarded-for",
    "x-real-ip",
];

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
struct Header {
    name: String,
    value: String,
    note: Option<&'static str>,
    hidden: bool,
}

#[derive(Serialize)]
struct Inspect {
    method: String,
    path: String,
    query: Vec<Pair>,
    headers: Vec<Header>,
}

fn collect_headers(headers: &HeaderMap) -> Vec<Header> {
    headers
        .iter()
        .map(|(n, v)| {
            let hidden = SENSITIVE_HEADERS.contains(&n.as_str());
            let value = if hidden {
                "".to_string()
            } else {
                v.to_str().unwrap_or("[not text]").to_owned()
            };
            Header {
                name: n.to_string(),
                value,
                note: None,
                hidden,
            }
        })
        .collect()
}

async fn inspect(
    method: Method,
    uri: Uri,
    Query(pair): Query<Vec<(String, String)>>,
    headers: HeaderMap,
) -> Json<Inspect> {
    let queries = pair
        .into_iter()
        .map(|(n, v)| Pair { name: n, value: v })
        .collect();
    let response = Inspect {
        method: method.to_string(),
        path: uri.path().to_owned(),
        query: queries,
        headers: collect_headers(&headers),
    };
    Json(response)
}

async fn health_check() -> Json<Health> {
    Json(Health {
        message: "Ok, I don't why do you need this message.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn cookie_is_hidden() {
        // 1. make an empty HeaderMap (it has to be mutable)
        let mut headers = HeaderMap::new();

        // 2. insert a cookie with a fake secret
        let secret = "session=supersecret";
        headers.insert("cookie", HeaderValue::from_static(secret));

        // 3. call collect_headers
        let collected = collect_headers(&headers);

        // 4. assert that hidden is true
        let cookie = collected
            .iter()
            .find(|h| h.name == "cookie")
            .expect("cookie header should be present");
        assert!(cookie.hidden);

        // 5. assert that no value contains the secret
        assert!(collected.iter().all(|h| !h.value.contains("supersecret")));
    }
}
