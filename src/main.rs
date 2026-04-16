use axum::Router;
use project_yamanashi::{AppResult, database, routes};
use std::env;
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> AppResult<()> {
    dotenvy::dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = database::init_pool(&database_url).await?;

    // Build our application with routes
    let app = Router::new()
        .nest("/api", routes::wine_routes())
        .with_state(pool);

    // Run it
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("🚀 Server starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();

    Ok(())
}
