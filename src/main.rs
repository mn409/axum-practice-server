use axum::{Json, Router, body, extract::Path, http::status, routing::{get, post}};
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use axum::extract::State;

#[derive(Clone)]
struct AppState {
    tasks: Arc<Mutex<Vec<String>>>
}

#[derive(Deserialize)]
struct Greet {
    name: String,
}

#[tokio::main]
async fn main() {
    
    let state = AppState {
        tasks: Arc::new(Mutex::new(Vec::new()))
    };

    let router = Router::new()
    .route("/", get(hello))
    .route("/about", get(about))
    .route("/greet/:name", get(greet))
    .route("/greet", post(greet_post))
    .route("/add_task", post(add_task))
    .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await.unwrap();
    axum::serve(listener, router).await.unwrap();
}

async fn hello() -> String {
    "Hello from Axumm!".to_string()
}

async fn about() -> String {
    "This side about!".to_string()
}

async fn greet(Path(name): Path<String>) -> String {
    format!("your name is here {}", name)
}

async fn greet_post(Json(payload): Json<Greet>) -> String {
    format!("this is your post {}", payload.name)
}

async fn add_task(State(state): State<AppState>, body: String) -> String {
    let mut tasks = state.tasks.lock().unwrap();
    tasks.push(body);
    format!("Task added! Total task: {}", tasks.len())
} 