use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ConnectorJob {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub source: String,
    pub status: String,
    pub rows_total: i32,
    pub rows_ingested: i32,
    pub rows_failed: i32,
    pub error_summary: Option<String>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}
