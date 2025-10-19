use axum::{extract::State, middleware::from_fn, routing::{get, post}, Router};
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Sqlite};
use axum::middleware::Next;
use axum::extract::Request;
use axum::response::Response;

#[tokio::main]
async fn main() {
    // get db pool
    let pool = db::db().await.unwrap();

    // build our application with a single route
    let app = Router::new()
        .route("/", get(handle_hello_world))
        .route("/users/{id}", get(handle_get_user_age))
        .route("/create/", post(handle_create_user))
        .route_layer(from_fn(say_hello_first))
        .with_state(pool);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// hello world handler
async fn handle_hello_world() -> String {
    "Hello, World!".to_string()
}

// get user age handler
async fn handle_get_user_age(
    State(pool): State<Pool<Sqlite>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> String {
    let row: Option<(i64,)> = sqlx::query_as("SELECT age FROM users WHERE id = ?")
        .bind(id)
        .fetch_one(&pool)
        .await
        .ok();

    match row {
        None => format!("User with id {} not found", id),
        Some(row) => format!("User with id {} is {} years old", id, row.0),
    }
}

#[derive(Deserialize, Serialize)]
struct CreateUser {
    name: String,
    age: i64,
}

// create user handler
async fn handle_create_user(
    State(pool): State<Pool<Sqlite>>,
    axum::Json(payload): axum::Json<CreateUser>,
) -> String {
    let result = sqlx::query("INSERT INTO users (name, age) VALUES (?, ?)")
        .bind(&payload.name)
        .bind(payload.age)
        .execute(&pool)
        .await;

    match result {
        Ok(_) => format!("User {} created successfully", payload.name),
        Err(e) => format!("Failed to create user: {}", e),
    }
}

async fn say_hello_first(req: Request, next: Next) -> Response {
    println!("Hello from the middleware!");
    next.run(req).await
}

mod constants;
mod db;
