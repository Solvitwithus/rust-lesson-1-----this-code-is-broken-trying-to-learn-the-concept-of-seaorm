use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateSupplier {
    pub name: String,
    pub email: String,
    pub phone1: String,
    pub phone2: Option<String>,
    pub goods_supplied: Option<String>,
    pub nickname: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SupplierResponse {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub phone1: String,
    pub phone2: Option<String>,
    pub goods_supplied: Option<String>,
    pub nickname: Option<String>,
    pub created_at: String,
}
