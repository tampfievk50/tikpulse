use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::dto::ProductFilter::ProductFilter;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AlertRule {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub filter: ProductFilter,
    /// "telegram" | "lark" | "webhook"
    pub channel: String,
    /// Telegram chat_id or Lark/Webhook URL
    pub channel_target: String,
    pub is_active: bool,
    pub last_triggered_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateAlertRuleCommand {
    pub name: String,
    pub filter: ProductFilter,
    pub channel: String,
    pub channel_target: String,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateAlertRuleCommand {
    pub name: Option<String>,
    pub filter: Option<ProductFilter>,
    pub channel: Option<String>,
    pub channel_target: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AlertDispatchResult {
    pub rule_id: Uuid,
    pub rule_name: String,
    pub matched_count: usize,
    pub sent: bool,
    pub message: String,
}
