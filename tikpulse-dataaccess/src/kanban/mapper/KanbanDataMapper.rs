use sea_orm::{NotSet, Set};
use tikpulse_domain::dto::KanbanItem::KanbanItem;
use uuid::Uuid;

use crate::kanban::entity::KanbanItemEntity;

pub struct KanbanDataMapper;

impl KanbanDataMapper {
    pub fn to_active_model(
        item: &KanbanItem,
        actor_id: Option<Uuid>,
        is_insert: bool,
    ) -> KanbanItemEntity::ActiveModel {
        KanbanItemEntity::ActiveModel {
            id: Set(item.id),
            tenant_id: Set(item.tenant_id),
            product_id: Set(item.product_id),
            stage: Set(item.stage.clone()),
            assignee_name: Set(item.assignee_name.clone()),
            notes: Set(item.notes.clone()),
            actual_gmv_vnd: Set(item.actual_gmv_vnd),
            actual_comm_vnd: Set(item.actual_comm_vnd),
            created_at: Set(item.created_at),
            updated_at: Set(item.updated_at),
            created_by: if is_insert { Set(actor_id) } else { NotSet },
            updated_by: Set(actor_id),
        }
    }
}
