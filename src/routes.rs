use axum::Router;
use std::sync::Arc;
use sea_orm::DatabaseConnection;
use crate::handlers::supplier::{create_supplier, list_suppliers};

pub fn supplier_routes(db: Arc<DatabaseConnection>) -> Router {
    Router::new()
        .route("/suppliers", axum::routing::post(create_supplier))
        .route("/suppliers", axum::routing::get(list_suppliers))
        .with_state(db)
}
