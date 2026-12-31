use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProductScore {
    pub product_id: Uuid,
    pub score_date: NaiveDate,
    pub sold_3d: i32,
    pub sold_7d: i32,
    pub sold_14d: i32,
    pub acceleration: f64,
    pub is_mega_sale_excluded: bool,
    pub velocity_score: f64,
    pub margin_score: f64,
    pub saturation_score: f64,
    pub price_fit_score: f64,
    pub quality_score: f64,
    pub opportunity_score: f64,
    pub net_comm_vnd: i64,
    pub flags: Vec<String>,
    pub computed_at: DateTime<Utc>,
}
