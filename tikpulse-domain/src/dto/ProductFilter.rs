use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
pub struct ProductFilter {
    pub q: Option<String>,
    pub category: Option<String>,
    pub min_price_vnd: Option<i64>,
    pub max_price_vnd: Option<i64>,
    pub min_commission_pct: Option<f64>,
    pub min_score: Option<f64>,
    pub max_creators: Option<i32>,
    pub sort_by: Option<String>,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}
