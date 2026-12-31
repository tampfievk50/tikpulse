use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProductSummary {
    pub id: Uuid,
    pub external_id: String,
    pub title: String,
    pub category_path: Option<String>,
    pub image_url: Option<String>,
    pub product_url: Option<String>,
    pub platform: String,
    pub region: String,
    pub shop_name: Option<String>,
    pub shop_rating: Option<f64>,
    pub snapshot_date: Option<NaiveDate>,
    pub price_vnd: Option<i64>,
    pub commission_pct: Option<f64>,
    pub net_comm_vnd: i64,
    pub total_sold: Option<i64>,
    pub sold_7d: i32,
    pub acceleration: f64,
    pub is_mega_sale_excluded: bool,
    pub gmv_vnd_est: Option<i64>,
    pub active_creators: Option<i32>,
    pub stock: Option<i32>,
    pub opportunity_score: f64,
    pub velocity_score: f64,
    pub margin_score: f64,
    pub saturation_score: f64,
    pub flags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProductPage {
    pub items: Vec<ProductSummary>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
}
