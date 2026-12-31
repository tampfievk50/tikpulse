use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Product {
    pub id: Uuid,
    pub shop_id: Option<Uuid>,
    pub platform: String,
    pub region: String,
    pub external_id: String,
    pub title: String,
    pub category_path: Option<String>,
    pub image_url: Option<String>,
    pub product_url: Option<String>,
    pub status: String,
    pub first_seen_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
