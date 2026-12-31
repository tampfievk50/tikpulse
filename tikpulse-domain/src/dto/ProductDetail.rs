use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::dto::Product::Product;
use crate::dto::ProductScore::ProductScore;
use crate::dto::ProductSnapshot::ProductSnapshot;
use crate::dto::Shop::Shop;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProductDetail {
    pub product: Product,
    pub shop: Option<Shop>,
    pub latest_score: Option<ProductScore>,
    pub snapshots: Vec<ProductSnapshot>,
}
