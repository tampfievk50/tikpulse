use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProductSnapshot {
    pub product_id: Uuid,
    pub snapshot_date: NaiveDate,
    pub source: String,
    pub price_vnd: i64,
    pub commission_pct: Option<f64>,
    pub total_sold: Option<i64>,
    pub gmv_vnd_est: Option<i64>,
    pub active_creators: Option<i32>,
    pub video_count: Option<i32>,
    pub live_count: Option<i32>,
    pub ad_share_pct: Option<f64>,
    pub stock: Option<i32>,
    pub recorded_at: DateTime<Utc>,
}
