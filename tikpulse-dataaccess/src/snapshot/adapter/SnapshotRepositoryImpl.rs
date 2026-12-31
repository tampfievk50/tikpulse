use async_trait::async_trait;
use chrono::NaiveDate;
use tracing::error;
use uuid::Uuid;

use tikpulse_domain::dto::ProductSnapshot::ProductSnapshot;
use tikpulse_domain::port::output::SnapshotRepositoryPort::SnapshotRepositoryPort;
use tikpulse_domain::r#enum::DomainError::DomainError;

use crate::snapshot::mapper::SnapshotDataMapper::SnapshotDataMapper;
use crate::snapshot::repository::SnapshotSeaOrmRepository::SnapshotSeaOrmRepository;

pub struct SnapshotRepositoryImpl {
    sea_orm_repo: SnapshotSeaOrmRepository,
}

impl SnapshotRepositoryImpl {
    pub fn new(sea_orm_repo: SnapshotSeaOrmRepository) -> Self {
        Self { sea_orm_repo }
    }
}

#[async_trait]
impl SnapshotRepositoryPort for SnapshotRepositoryImpl {
    async fn upsert_snapshot(&self, snapshot: &ProductSnapshot) -> Result<(), DomainError> {
        self.sea_orm_repo.upsert(snapshot).await.map_err(|e| {
            error!(error = %e, "Failed to upsert snapshot");
            DomainError::InternalError(e.to_string())
        })
    }

    async fn list_by_product(
        &self,
        product_id: Uuid,
        from_date: Option<NaiveDate>,
        to_date: Option<NaiveDate>,
    ) -> Result<Vec<ProductSnapshot>, DomainError> {
        self.sea_orm_repo
            .list_by_product(product_id, from_date, to_date)
            .await
            .map(|rows| rows.iter().map(SnapshotDataMapper::to_domain).collect())
            .map_err(|e| {
                error!(error = %e, "Failed to list snapshots");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn list_recent_for_scoring(
        &self,
        product_id: Uuid,
        up_to_date: NaiveDate,
        lookback_days: i64,
    ) -> Result<Vec<ProductSnapshot>, DomainError> {
        let from_date = up_to_date - chrono::Duration::days(lookback_days);
        self.list_by_product(product_id, Some(from_date), Some(up_to_date))
            .await
    }
}
