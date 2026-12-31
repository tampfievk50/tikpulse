use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use tikpulse_domain::dto::ProductFilter::ProductFilter;

#[derive(Debug, Clone, Deserialize, IntoParams)]
pub struct ListProductsQuery {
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

impl From<ListProductsQuery> for ProductFilter {
    fn from(q: ListProductsQuery) -> Self {
        Self {
            q: q.q,
            category: q.category,
            min_price_vnd: q.min_price_vnd,
            max_price_vnd: q.max_price_vnd,
            min_commission_pct: q.min_commission_pct,
            min_score: q.min_score,
            max_creators: q.max_creators,
            sort_by: q.sort_by,
            page: q.page,
            page_size: q.page_size,
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct RecomputeScoresRequest {
    pub score_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RecomputeScoresResponse {
    pub score_date: NaiveDate,
    pub products_scored: usize,
}
