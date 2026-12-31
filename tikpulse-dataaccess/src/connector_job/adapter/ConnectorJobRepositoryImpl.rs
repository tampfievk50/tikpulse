use async_trait::async_trait;
use tracing::error;
use uuid::Uuid;

use tikpulse_domain::dto::ConnectorJob::ConnectorJob;
use tikpulse_domain::port::output::ConnectorJobRepositoryPort::ConnectorJobRepositoryPort;
use tikpulse_domain::r#enum::DomainError::DomainError;

use crate::connector_job::mapper::ConnectorJobDataMapper::ConnectorJobDataMapper;
use crate::connector_job::repository::ConnectorJobSeaOrmRepository::ConnectorJobSeaOrmRepository;

pub struct ConnectorJobRepositoryImpl {
    sea_orm_repo: ConnectorJobSeaOrmRepository,
}

impl ConnectorJobRepositoryImpl {
    pub fn new(sea_orm_repo: ConnectorJobSeaOrmRepository) -> Self {
        Self { sea_orm_repo }
    }
}

#[async_trait]
impl ConnectorJobRepositoryPort for ConnectorJobRepositoryImpl {
    async fn insert(&self, job: &ConnectorJob, created_by: Option<Uuid>) -> Result<(), DomainError> {
        self.sea_orm_repo
            .insert(ConnectorJobDataMapper::to_active_model(job, created_by, true))
            .await
            .map_err(|e| {
                error!(error = %e, "Failed to insert connector job");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn update(&self, job: &ConnectorJob, updated_by: Option<Uuid>) -> Result<(), DomainError> {
        self.sea_orm_repo
            .update(ConnectorJobDataMapper::to_active_model(job, updated_by, false))
            .await
            .map_err(|e| {
                error!(error = %e, "Failed to update connector job");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn list_by_tenant(&self, tenant_id: Uuid, limit: u64) -> Result<Vec<ConnectorJob>, DomainError> {
        self.sea_orm_repo
            .list_by_tenant(tenant_id, limit)
            .await
            .map(|rows| rows.iter().map(ConnectorJobDataMapper::to_domain).collect())
            .map_err(|e| {
                error!(error = %e, "Failed to list connector jobs");
                DomainError::InternalError(e.to_string())
            })
    }
}
