use dotenvy::dotenv;
use std::env;
use tracing_subscriber;
mod app;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // load .env
    dotenv().ok();

    // init tracing/logging
    tracing_subscriber::fmt::init();

    let addr = std::env::var("LISTEN_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());
    tracing::info!("Starting server at {}", addr);

    app::run(addr).await?;
    Ok(())
}
