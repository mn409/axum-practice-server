use std::sync::{Arc, Mutex};

use serde::Serialize;

#[derive(Clone)]
pub struct AppState {
    pub tasks: Arc<Mutex<Vec<String>>>,
    pub pool: sqlx::PgPool,
}

#[derive(serde::Deserialize)]
pub struct Greet {
    pub name: String,
}

#[derive(serde::Deserialize)]
pub struct NewTask {
    pub id: i32,
    pub title: String,
}

#[derive(serde::Deserialize)]
pub struct UpdateTask {
    pub id: i32,
    pub status: String,
}

#[derive(serde::Deserialize)]
pub struct DeleteTask {
    pub id: i32,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Task {
    pub id: i32,
    pub title: String,
    pub description: String,
    pub status: String,
}

#[derive(Serialize)]
pub struct ApiResponse {
    pub message: String,
}