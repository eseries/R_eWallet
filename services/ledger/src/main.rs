use axum::{Json, Router, routing::get};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "ledger" }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env. dotenvy searches the current folder and its parents.
    // `.ok()` ignores a missing file, so real environment variables still work in production.
    dotenvy::dotenv().ok();

    // `?` returns the error from main instead of panicking.
    let database_url = std::env::var("DATABASE_URL")?;

    // Connect to the database BEFORE accepting requests.
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    println!("connected to database"); // never print the URL: real ones contain passwords

    // `pool` is unused until step 2 (AppState), so Rust would warn about it.
    // This line keeps the compiler quiet for now; remove it when you add AppState.
    let _ = &pool;

    let app = Router::new().route("/health", get(health));

    // Bind to localhost only. The ledger must never be reachable from the internet.
    let addr = "127.0.0.1:4000";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("ledger listening on http://{addr}");

    axum::serve(listener, app).await?;
    Ok(())
}
