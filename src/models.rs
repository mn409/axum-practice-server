use std::sync::{Arc, Mutex};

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