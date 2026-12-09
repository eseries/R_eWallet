use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "ledger" }))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/health", get(health));

    // Bind to localhost only. The ledger must never be reachable from the internet.
    let addr = "127.0.0.1:4000";
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("could not bind to address");

        //load .env with dotenvy::dotenvy::dotenv().ok();
dotenvy::dotenv().ok();

//Read DATABASE_URL from .env
let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env");

//create pgPool with
let db_pool = sqlx::PgPool::connect(&database_url).await.expect("Failed to create pool");

//Print connected to database
println!("Connected to database: {}", database_url);

//Then start existing / health server.

    println!("ledger listening on http://{addr}");
    axum::serve(listener, app).await.expect("server error");
}

