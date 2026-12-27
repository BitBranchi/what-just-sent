use axum::{
    Json, Router,
    extract::Query,
    http::{HeaderMap, Method, Uri},
    routing::get,
};
use serde::Serialize;
use tower_http::services::ServeDir;

const SENSITIVE_HEADERS: &[&str] = &[
    "cookie",
    "authorization",
    "proxy-authorization",
    "forwarded",
    "x-forwarded-for",
    "x-real-ip",
    "cf-connecting-ip",
    "cf-connecting-ipv6",
    "true-client-ip",
    "cf-ipcountry",
];

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/inspect", get(inspect))
        .fallback_service(ServeDir::new("../frontend"));
    let addr = match std::env::var("PORT") {
        Ok(port) => format!("0.0.0.0:{port}"),
        Err(_) => "127.0.0.1:3000".to_string(),
    };
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("failed to bind");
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
                note: note_for(n.as_str()),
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
        message: "Ok, I don't know why do you need this message.",
    })
}

fn note_for(name: &str) -> Option<&'static str> {
    match name {
        "host" => Some("The site and port you're asking for."),
        "user-agent" => {
            Some("How your browser or tool describes itself. It can be inaccurate or faked.")
        }
        "accept" => Some("Which kinds of content you can handle. */* means anything."),
        "accept-language" => Some("The languages you prefer, in order."),
        "accept-encoding" => Some("Which compression formats you can unpack."),
        "connection" => Some("Whether to keep the connection open for more requests."),
        "referer" => {
            Some("The page the request came from. The misspelling is part of the standard.")
        }
        "origin" => Some("The site that made the request, without the page path."),
        "cache-control" => Some("How you want caches to treat this request."),
        "dnt" => Some("An old \"Do Not Track\" wish that sites could ignore."),
        "sec-fetch-site" => Some("Whether the request came from the same site or another one."),
        "sec-fetch-mode" => {
            Some("What type of request it is, such as a page load or a script's fetch.")
        }
        "sec-fetch-dest" => Some("What the response will be used for, such as an image or a page."),
        "sec-ch-ua" => Some("A short list of your browser's brand and version."),
        "sec-ch-ua-mobile" => Some("Whether the browser wants a mobile experience."),
        "sec-ch-ua-platform" => Some("Your operating system."),
        "cookie" => Some("Data a site saved in your browser, often to keep you logged in."),
        "authorization" => Some("Login details or a token proving who you are."),
        "proxy-authorization" => Some("Login details for a proxy between you and the site."),
        "forwarded" | "x-forwarded-for" => {
            Some("Added by proxies to record your original IP address.")
        }
        "x-real-ip" => Some("Another way a proxy passes along your IP address."),
        _ => None,
    }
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
