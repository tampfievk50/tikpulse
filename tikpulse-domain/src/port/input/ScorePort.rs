use async_trait::async_trait;
use chrono::NaiveDate;

use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait ScorePort: Send + Sync {
    async fn recompute_scores(&self, score_date: NaiveDate) -> Result<usize, DomainError>;
}
