use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub const KANBAN_STAGES: &[&str] = &[
    "research",
    "sample_requested",
    "scripting",
    "filmed",
    "posted",
    "winner",
    "dropped",
];

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct KanbanItem {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub product_title: Option<String>,
    pub stage: String,
    pub assignee_name: Option<String>,
    pub notes: Option<String>,
    pub actual_gmv_vnd: i64,
    pub actual_comm_vnd: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateKanbanItemCommand {
    pub product_id: Uuid,
    pub stage: Option<String>,
    pub assignee_name: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateKanbanItemCommand {
    pub stage: Option<String>,
    pub assignee_name: Option<String>,
    pub notes: Option<String>,
    pub actual_gmv_vnd: Option<i64>,
    pub actual_comm_vnd: Option<i64>,
}
