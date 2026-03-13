use axum:: {
    extract:: {Path, State},
    http:: StatusCode,
    routing:: {get, post, put, delete},
    Json, Router, serve
};
use serde::{Deserialize, Serialize};
use std:: {
    collections:: HashMap,
    sync:: {Arc, Mutex}
};

use tokio::net::TcpListener;

#[derive(Clone, Serialize, Deserialize)]
struct Task {
    id: u64,
    title: String,
    completed: bool
}

type AppState = Arc<Mutex<HashMap<u64, Task>>>;

#[tokio::main]
async fn main() {
    let state: AppState = Arc::new(Mutex::new(HashMap::new()));
    let app = Router:: new()
        .route("/tasks", get(get_all_tasks))
        .route("/tasks", post(create_task))
        .route("/tasks/:id", get(get_task))
        .route("/tasks/:id", put(update_task))
        .route("/tasks/:id", delete(delete_task))
        .with_state(state);

    println!("Server is running on http://127.0.0.1:3000");
    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();
    serve(listener, app).await.unwrap();
}


async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<Task>
) -> (StatusCode, Json<Task>) {
    let mut db = state.lock().unwrap();
    db.insert(payload.id, payload.clone());

    (StatusCode:: CREATED, Json(payload))
}

async fn get_all_tasks(
    State(state): State<AppState>
) -> Json<Vec<Task>> {
    let db = state.lock().unwrap();
    let tasks: Vec<Task> = db.values().cloned().collect();
    Json(tasks)
}

async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<u64>
) -> Result<Json<Task>, StatusCode> {
    let db = state.lock().unwrap();

    match db.get(&id) {
        Some(task)=> Ok(Json(task.clone())),
        None => Err(StatusCode:: NOT_FOUND)
    }
}

async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(payload): Json<Task>,
) -> Result<Json<Task>, StatusCode> {
    let mut db = state.lock().unwrap();
    
    if db.contains_key(&id) {
        db.insert(id, payload.clone());
        Ok(Json(payload))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}


async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> StatusCode {
    let mut db = state.lock().unwrap();
    
    if db.remove(&id).is_some() {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}