use async_trait::async_trait;
use uuid::Uuid;

use crate::dto::KanbanItem::{CreateKanbanItemCommand, KanbanItem, UpdateKanbanItemCommand};
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait KanbanPort: Send + Sync {
    async fn list_items(&self, tenant_id: Uuid) -> Result<Vec<KanbanItem>, DomainError>;
    async fn create_item(
        &self,
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        cmd: CreateKanbanItemCommand,
    ) -> Result<KanbanItem, DomainError>;
    async fn update_item(
        &self,
        tenant_id: Uuid,
        item_id: Uuid,
        user_id: Option<Uuid>,
        cmd: UpdateKanbanItemCommand,
    ) -> Result<KanbanItem, DomainError>;
    async fn delete_item(&self, tenant_id: Uuid, item_id: Uuid) -> Result<bool, DomainError>;
}
