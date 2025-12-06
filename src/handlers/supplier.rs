use axum::{extract::State, Json, response::IntoResponse, http::StatusCode};
use sea_orm::{EntityTrait, ActiveModelTrait, Set, QueryOrder};
use crate::entities::supplier;
use crate::dto::{CreateSupplier, SupplierResponse};
use sea_orm::DatabaseConnection;
use chrono::Utc;
use std::sync::Arc;

pub async fn create_supplier(
    State(db): State<Arc<DatabaseConnection>>,
    Json(payload): Json<CreateSupplier>,
) -> impl IntoResponse {
    // simple validation
    if payload.name.trim().is_empty() || payload.email.trim().is_empty() || payload.phone1.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": "name, email and phone1 are required"}))).into_response();
    }

    let now = Utc::now().to_rfc3339();

    let active = supplier::ActiveModel {
        id: Default::default(),
        name: Set(payload.name.clone()),
        email: Set(payload.email.clone()),
        phone1: Set(payload.phone1.clone()),
        phone2: Set(payload.phone2.clone()),
        goods_supplied: Set(payload.goods_supplied.clone()),
        nickname: Set(payload.nickname.clone()),
        created_at: Set(now.clone()),
    };

    match active.insert(db.as_ref()).await {
        Ok(model) => {
            let resp = SupplierResponse {
                id: model.id,
                name: model.name,
                email: model.email,
                phone1: model.phone1,
                phone2: model.phone2,
                goods_supplied: model.goods_supplied,
                nickname: model.nickname,
                created_at: model.created_at,
            };
            (StatusCode::CREATED, Json(resp)).into_response()
        }
        Err(err) => {
            tracing::error!("DB insert error: {:?}", err);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":"failed to create supplier"}))).into_response()
        }
    }
}

pub async fn list_suppliers(State(db): State<Arc<DatabaseConnection>>) -> impl IntoResponse {
    let res = supplier::Entity::find().order_by_desc(supplier::Column::Id).all(db.as_ref()).await;
    match res {
        Ok(models) => {
            let mapped: Vec<SupplierResponse> = models.into_iter().map(|m| SupplierResponse {
                id: m.id,
                name: m.name,
                email: m.email,
                phone1: m.phone1,
                phone2: m.phone2,
                goods_supplied: m.goods_supplied,
                nickname: m.nickname,
                created_at: m.created_at,
            }).collect();
            (StatusCode::OK, Json(mapped)).into_response()
        }
        Err(err) => {
            tracing::error!("DB query error: {:?}", err);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":"failed to fetch suppliers"}))).into_response()
        }
    }
}
