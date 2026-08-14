use axum::{Router, routing::{get, post}};
use std::sync::{Arc, Mutex};
use sqlx::postgres::PgPoolOptions;

mod models;
mod handlers;

use models::AppState;
use handlers::{hello, about, greet, greet_post, add_task, list_tasks_db, add_task_db, update_task_db, delete_task};


#[tokio::main]
async fn main() {

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect("postgres://postgres:post&post@localhost:5432/task_manager")
        .await
        .unwrap();
    
    let state = AppState {
        tasks: Arc::new(Mutex::new(Vec::new())),
        pool,
    };

    let router = Router::new()
    .route("/", get(hello))
    .route("/about", get(about))
    .route("/greet/:name", get(greet))
    .route("/greet", post(greet_post))
    .route("/add_task", post(add_task))
    .route("/tasks", get(list_tasks_db))
    .route("/new_task", post(add_task_db))
    .route("/update_task", post(update_task_db))
    .route("/delete_task", post(delete_task))
    .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await.unwrap();
    axum::serve(listener, router).await.unwrap();
}