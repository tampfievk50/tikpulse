use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Normalized product + snapshot record produced by any connector (CSV, TikTok API, Kalodata API).
/// Intentionally contains NO personal data (PII-free for Vietnam PDPL compliance).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportRecord {
    pub platform: String,
    pub region: String,
    pub external_id: String,
    pub title: String,
    pub category_path: Option<String>,
    pub image_url: Option<String>,
    pub product_url: Option<String>,
    pub shop_external_id: Option<String>,
    pub shop_name: Option<String>,
    pub shop_rating: Option<f64>,
    pub snapshot_date: NaiveDate,
    pub price_vnd: i64,
    pub commission_pct: Option<f64>,
    pub total_sold: Option<i64>,
    pub gmv_vnd_est: Option<i64>,
    pub active_creators: Option<i32>,
    pub video_count: Option<i32>,
    pub live_count: Option<i32>,
    pub ad_share_pct: Option<f64>,
    pub stock: Option<i32>,
}
