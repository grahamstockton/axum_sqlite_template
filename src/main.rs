use axum::{Router, extract::State, routing::get};
use sqlx::{Pool, Sqlite};

#[tokio::main]
async fn main() {
    // get db pool
    let pool = db::db().await.unwrap();

    // build our application with a single route
    let app = Router::new()
        .route("/", get(handle_hello_world))
        .with_state(pool);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// hello world handler -- grabs greeting from database and returns it as a string
async fn handle_hello_world(State(pool): State<Pool<Sqlite>>) -> String {
    // Fetch greeting from database
    let row: (String,) = sqlx::query_as("SELECT message FROM greetings LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    row.0
}

mod constants;
mod db;
