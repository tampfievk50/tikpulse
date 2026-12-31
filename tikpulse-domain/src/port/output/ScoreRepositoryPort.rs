use async_trait::async_trait;
use uuid::Uuid;

use crate::dto::ProductFilter::ProductFilter;
use crate::dto::ProductScore::ProductScore;
use crate::dto::ProductSummary::ProductPage;
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait ScoreRepositoryPort: Send + Sync {
    async fn upsert_score(&self, score: &ProductScore) -> Result<(), DomainError>;
    async fn find_latest_by_product(&self, product_id: Uuid) -> Result<Option<ProductScore>, DomainError>;
    async fn query_ranked_products(&self, filter: &ProductFilter) -> Result<ProductPage, DomainError>;
}
