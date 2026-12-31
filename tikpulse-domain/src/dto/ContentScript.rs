use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PolicyWarning {
    pub keyword: String,
    /// "high" | "medium"
    pub severity: String,
    pub reason: String,
    pub suggestion: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ContentScript {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub persona: String,
    pub dialect: String,
    pub hook_text: String,
    pub body_text: String,
    pub cta_text: String,
    pub policy_warnings: Vec<PolicyWarning>,
    pub provider: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GenerateScriptCommand {
    pub product_id: Uuid,
    /// "me_bim" | "van_phong" | "sinh_vien" | "chuyen_gia"
    pub persona: Option<String>,
    /// "north" | "south" | "neutral"
    pub dialect: Option<String>,
    pub extra_notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PolicyCheckResult {
    pub safe: bool,
    pub warnings: Vec<PolicyWarning>,
}
