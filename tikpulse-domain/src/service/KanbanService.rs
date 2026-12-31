use async_trait::async_trait;
use chrono::Utc;
use std::sync::Arc;
use uuid::Uuid;

use crate::dto::KanbanItem::{
    CreateKanbanItemCommand, KanbanItem, UpdateKanbanItemCommand, KANBAN_STAGES,
};
use crate::port::input::KanbanPort::KanbanPort;
use crate::port::output::KanbanRepositoryPort::KanbanRepositoryPort;
use crate::port::output::ProductRepositoryPort::ProductRepositoryPort;
use crate::r#enum::DomainError::DomainError;

pub struct KanbanService {
    kanban_repo: Arc<dyn KanbanRepositoryPort>,
    product_repo: Arc<dyn ProductRepositoryPort>,
}

impl KanbanService {
    pub fn new(
        kanban_repo: Arc<dyn KanbanRepositoryPort>,
        product_repo: Arc<dyn ProductRepositoryPort>,
    ) -> Self {
        Self {
            kanban_repo,
            product_repo,
        }
    }

    fn validate_stage(stage: &str) -> Result<String, DomainError> {
        let s = stage.trim().to_lowercase();
        if KANBAN_STAGES.contains(&s.as_str()) {
            Ok(s)
        } else {
            Err(DomainError::ValidationError(format!(
                "Invalid stage '{}'. Allowed: {}",
                stage,
                KANBAN_STAGES.join(", ")
            )))
        }
    }
}

#[async_trait]
impl KanbanPort for KanbanService {
    async fn list_items(&self, tenant_id: Uuid) -> Result<Vec<KanbanItem>, DomainError> {
        self.kanban_repo.list_by_tenant(tenant_id).await
    }

    async fn create_item(
        &self,
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        cmd: CreateKanbanItemCommand,
    ) -> Result<KanbanItem, DomainError> {
        let product = self
            .product_repo
            .find_product_by_id(cmd.product_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("Product {} not found", cmd.product_id)))?;

        let stage = Self::validate_stage(cmd.stage.as_deref().unwrap_or("research"))?;
        let now = Utc::now();
        let item = KanbanItem {
            id: Uuid::new_v4(),
            tenant_id,
            product_id: cmd.product_id,
            product_title: Some(product.title),
            stage,
            assignee_name: cmd.assignee_name,
            notes: cmd.notes,
            actual_gmv_vnd: 0,
            actual_comm_vnd: 0,
            created_at: now,
            updated_at: now,
        };
        self.kanban_repo.insert(&item, user_id).await?;
        Ok(item)
    }

    async fn update_item(
        &self,
        tenant_id: Uuid,
        item_id: Uuid,
        user_id: Option<Uuid>,
        cmd: UpdateKanbanItemCommand,
    ) -> Result<KanbanItem, DomainError> {
        let mut item = self
            .kanban_repo
            .find_by_id(tenant_id, item_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("Kanban item {} not found", item_id)))?;

        if let Some(stage) = cmd.stage {
            item.stage = Self::validate_stage(&stage)?;
        }
        if let Some(assignee) = cmd.assignee_name {
            item.assignee_name = Some(assignee);
        }
        if let Some(notes) = cmd.notes {
            item.notes = Some(notes);
        }
        if let Some(gmv) = cmd.actual_gmv_vnd {
            item.actual_gmv_vnd = gmv.max(0);
        }
        if let Some(comm) = cmd.actual_comm_vnd {
            item.actual_comm_vnd = comm.max(0);
        }
        item.updated_at = Utc::now();

        self.kanban_repo.update(&item, user_id).await?;
        Ok(item)
    }

    async fn delete_item(&self, tenant_id: Uuid, item_id: Uuid) -> Result<bool, DomainError> {
        self.kanban_repo.delete_by_id(tenant_id, item_id).await
    }
}
