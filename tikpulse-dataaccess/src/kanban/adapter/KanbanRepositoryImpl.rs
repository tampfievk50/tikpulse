use async_trait::async_trait;
use tracing::error;
use uuid::Uuid;

use tikpulse_domain::dto::KanbanItem::KanbanItem;
use tikpulse_domain::port::output::KanbanRepositoryPort::KanbanRepositoryPort;
use tikpulse_domain::r#enum::DomainError::DomainError;

use crate::kanban::mapper::KanbanDataMapper::KanbanDataMapper;
use crate::kanban::repository::KanbanSeaOrmRepository::KanbanSeaOrmRepository;

pub struct KanbanRepositoryImpl {
    sea_orm_repo: KanbanSeaOrmRepository,
}

impl KanbanRepositoryImpl {
    pub fn new(sea_orm_repo: KanbanSeaOrmRepository) -> Self {
        Self { sea_orm_repo }
    }
}

#[async_trait]
impl KanbanRepositoryPort for KanbanRepositoryImpl {
    async fn insert(&self, item: &KanbanItem, actor_id: Option<Uuid>) -> Result<(), DomainError> {
        self.sea_orm_repo
            .insert(KanbanDataMapper::to_active_model(item, actor_id, true))
            .await
            .map_err(|e| {
                error!(error = %e, "Failed to insert kanban item");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn update(&self, item: &KanbanItem, actor_id: Option<Uuid>) -> Result<(), DomainError> {
        self.sea_orm_repo
            .update(KanbanDataMapper::to_active_model(item, actor_id, false))
            .await
            .map_err(|e| {
                error!(error = %e, "Failed to update kanban item");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn find_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<KanbanItem>, DomainError> {
        self.sea_orm_repo
            .find_by_id(tenant_id, id)
            .await
            .map_err(|e| DomainError::InternalError(e.to_string()))
    }

    async fn list_by_tenant(&self, tenant_id: Uuid) -> Result<Vec<KanbanItem>, DomainError> {
        self.sea_orm_repo
            .list_by_tenant(tenant_id)
            .await
            .map_err(|e| DomainError::InternalError(e.to_string()))
    }

    async fn delete_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<bool, DomainError> {
        self.sea_orm_repo
            .delete_by_id(tenant_id, id)
            .await
            .map_err(|e| DomainError::InternalError(e.to_string()))
    }
}
