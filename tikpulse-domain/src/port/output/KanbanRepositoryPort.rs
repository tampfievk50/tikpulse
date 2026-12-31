use async_trait::async_trait;
use uuid::Uuid;

use crate::dto::KanbanItem::KanbanItem;
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait KanbanRepositoryPort: Send + Sync {
    async fn insert(&self, item: &KanbanItem, actor_id: Option<Uuid>) -> Result<(), DomainError>;
    async fn update(&self, item: &KanbanItem, actor_id: Option<Uuid>) -> Result<(), DomainError>;
    async fn find_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<KanbanItem>, DomainError>;
    async fn list_by_tenant(&self, tenant_id: Uuid) -> Result<Vec<KanbanItem>, DomainError>;
    async fn delete_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<bool, DomainError>;
}
