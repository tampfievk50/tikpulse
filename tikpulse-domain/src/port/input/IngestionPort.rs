use async_trait::async_trait;
use uuid::Uuid;

use crate::dto::ConnectorJob::ConnectorJob;
use crate::dto::ImportRecord::ImportRecord;
use crate::r#enum::DataSource::DataSource;
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait IngestionPort: Send + Sync {
    async fn ingest_records(
        &self,
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        source: DataSource,
        records: Vec<ImportRecord>,
        parse_errors: Vec<String>,
    ) -> Result<ConnectorJob, DomainError>;

    async fn list_jobs(&self, tenant_id: Uuid, limit: u64) -> Result<Vec<ConnectorJob>, DomainError>;
}
