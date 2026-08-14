use axum::{Json, Router, body, extract::Path, http::status, routing::{get, post}};
use serde::Deserialize;
use std::{fmt::format, sync::{Arc, Mutex}};
use axum::extract::State;
use sqlx::postgres::PgPoolOptions;

#[derive(Clone)]
struct AppState {
    tasks: Arc<Mutex<Vec<String>>>,
    pool: sqlx::PgPool,
}

#[derive(Deserialize)]
struct Greet {
    name: String,
}

#[derive(Deserialize)]
struct NewTask {
    id: i32,
    title: String,
}

#[derive(Deserialize)]
struct UpdateTask {
    id: i32,
    status: String,
}

#[derive(Deserialize)]
struct DeleteTask{
    id: i32,
}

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

async fn list_tasks_db(State(state): State<AppState>) -> String {
    let rows = sqlx::query_as::<_, (i32, String, String, String)>(
        "SELECT id, title, description, status FROM tasks"
    )
    .fetch_all(&state.pool)
    .await
    .unwrap();

    format!("{:?}", rows)
}

async fn add_task_db(State(state): State<AppState>, Json(payload): Json<NewTask>) -> String {    
    let result = sqlx::query(
    "INSERT INTO tasks (id, title, description, status) VALUES ($1, $2, $3, $4)"
    )
    .bind(payload.id)
    .bind(&payload.title)
    .bind("No description")
    .bind("Pending")
    .execute(&state.pool)
    .await
    .unwrap();

    format!("Task inserted! Rows affected: {}", result.rows_affected())
}

async fn update_task_db(State(state): State<AppState>, Json(payload): Json<UpdateTask>) -> String {
    let result = sqlx::query(
        "UPDATE tasks SET status = $1 WHERE id = $2"
    )
    .bind(&payload.status)
    .bind(payload.id)
    .execute(&state.pool)
    .await
    .unwrap();

    format!("Task updated! Rows affected: {}", result.rows_affected())
}

async fn delete_task(State(state): State<AppState>, Json(payload): Json<DeleteTask>) -> String {
   let result = sqlx::query(
            "DELETE FROM tasks WHERE id = $1"
     )
    .bind(payload.id)
    .execute(&state.pool)
    .await
    .unwrap();

format!("Task deleted! Rows affected: {}", result.rows_affected())
}