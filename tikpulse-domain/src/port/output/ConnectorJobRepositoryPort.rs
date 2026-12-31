use async_trait::async_trait;
use uuid::Uuid;

use crate::dto::ConnectorJob::ConnectorJob;
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait ConnectorJobRepositoryPort: Send + Sync {
    async fn insert(&self, job: &ConnectorJob, created_by: Option<Uuid>) -> Result<(), DomainError>;
    async fn update(&self, job: &ConnectorJob, updated_by: Option<Uuid>) -> Result<(), DomainError>;
    async fn list_by_tenant(&self, tenant_id: Uuid, limit: u64) -> Result<Vec<ConnectorJob>, DomainError>;
}
