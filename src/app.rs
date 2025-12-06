use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use crate::db::init_db_and_migrate;
use crate::routes::supplier_routes;
use std::sync::Arc;

pub async fn run(listen_addr: impl Into<String>) -> anyhow::Result<()> {
    // init DB (creates file and table if needed) and get connection
    let db = init_db_and_migrate().await?;
    // wrap in Arc so routes can clone it cheaply
    let state = Arc::new(db);

    // CORS config - use env CORS_ORIGIN
    let cors_origin = std::env::var("CORS_ORIGIN").unwrap_or_else(|_| "http://localhost:3000".into());
    let cors = CorsLayer::new()
        .allow_origin(cors_origin.parse::<http::HeaderValue>()?)
        .allow_methods(Any)
        .allow_headers(Any);

    // compose routes
    let app = Router::new()
        .nest("/api", supplier_routes(state.clone()))
        .layer(cors);

    let addr: SocketAddr = listen_addr.into().parse()?;
    tracing::info!("Listening on http://{}", addr);
    axum::Server::bind(&addr)
        .serve(app.into_make_service_with_connect_info::<SocketAddr>())
        .await?;
    Ok(())
}
