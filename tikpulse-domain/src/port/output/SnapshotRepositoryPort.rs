use async_trait::async_trait;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::dto::ProductSnapshot::ProductSnapshot;
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait SnapshotRepositoryPort: Send + Sync {
    async fn upsert_snapshot(&self, snapshot: &ProductSnapshot) -> Result<(), DomainError>;
    async fn list_by_product(
        &self,
        product_id: Uuid,
        from_date: Option<NaiveDate>,
        to_date: Option<NaiveDate>,
    ) -> Result<Vec<ProductSnapshot>, DomainError>;
    async fn list_recent_for_scoring(
        &self,
        product_id: Uuid,
        up_to_date: NaiveDate,
        lookback_days: i64,
    ) -> Result<Vec<ProductSnapshot>, DomainError>;
}
