use axum::{Json, extract::{Path, State}};
use crate::models::{ApiResponse, AppState, DeleteTask, Greet, NewTask, Task, UpdateTask};

pub async fn hello() -> String {
    "Hello from Axumm!".to_string()
}

pub async fn about() -> String {
    "This side about!".to_string()
}

pub async fn greet(Path(name): Path<String>) -> String {
    format!("your name is here {}", name)
}

pub async fn greet_post(Json(payload): Json<Greet>) -> String {
    format!("this is your post {}", payload.name)
}

pub async fn add_task(State(state): State<AppState>, body: String) -> String {
    let mut tasks = state.tasks.lock().unwrap();
    tasks.push(body);
    format!("Task added! Total task: {}", tasks.len())
}

pub async fn list_tasks_db(State(state): State<AppState>) -> Json<Vec<Task>> {
    let rows = sqlx::query_as::<_, Task>(
        "SELECT id, title, description, status FROM tasks"
    )
    .fetch_all(&state.pool)
    .await
    .unwrap();

    Json(rows)
}

pub async fn add_task_db(State(state): State<AppState>, Json(payload): Json<NewTask>) -> Json<ApiResponse> {    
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

    Json(ApiResponse { 
        message: format!("Task inserted! Rows affected: {}", result.rows_affected()) 
    })
}

pub async fn update_task_db(State(state): State<AppState>, Json(payload): Json<UpdateTask>) -> Json<ApiResponse> {
    let result = sqlx::query(
        "UPDATE tasks SET status = $1 WHERE id = $2"
    )
    .bind(&payload.status)
    .bind(payload.id)
    .execute(&state.pool)
    .await
    .unwrap();

    Json(ApiResponse { 
        message: format!("Task updated! Rows affected: {}", result.rows_affected()) 
    })
}

pub async fn delete_task(State(state): State<AppState>, Json(payload): Json<DeleteTask>) -> Json<ApiResponse> {
   let result = sqlx::query(
            "DELETE FROM tasks WHERE id = $1"
     )
    .bind(payload.id)
    .execute(&state.pool)
    .await
    .unwrap();

Json(ApiResponse { 
        message: format!("Task deleted! Rows affected: {}", result.rows_affected()) 
    })
}