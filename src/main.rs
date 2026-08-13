use axum::{routing::{get, post}, Router, Json};
use axum::extract::Path;
use serde::Deserialize;

#[derive(Deserialize)]
struct Greeting {
    name: String,
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(hello)).route("/about", get(about)).route("/greet/:name", get(greet)).route("/greet", post(greet_post));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn hello() -> String {
    "Hello from Axum!".to_string()
}

async fn about() -> String {
    "This is the About page".to_string()
}

async fn greet(Path(name): Path<String>) -> String {
    format!("Hello, {}!", name)
}

async fn greet_post(Json(payload): Json<Greeting>) -> String {
    format!("Hello, {}! (via POST)", payload.name)
} 