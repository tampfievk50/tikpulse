use async_trait::async_trait;
use uuid::Uuid;

use crate::dto::AlertRule::{
    AlertDispatchResult, AlertRule, CreateAlertRuleCommand, UpdateAlertRuleCommand,
};
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait AlertPort: Send + Sync {
    async fn list_rules(&self, tenant_id: Uuid) -> Result<Vec<AlertRule>, DomainError>;
    async fn create_rule(
        &self,
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        cmd: CreateAlertRuleCommand,
    ) -> Result<AlertRule, DomainError>;
    async fn update_rule(
        &self,
        tenant_id: Uuid,
        rule_id: Uuid,
        user_id: Option<Uuid>,
        cmd: UpdateAlertRuleCommand,
    ) -> Result<AlertRule, DomainError>;
    async fn delete_rule(&self, tenant_id: Uuid, rule_id: Uuid) -> Result<bool, DomainError>;
    async fn trigger_rule(&self, tenant_id: Uuid, rule_id: Uuid) -> Result<AlertDispatchResult, DomainError>;
    async fn run_all_active_rules(&self) -> Result<Vec<AlertDispatchResult>, DomainError>;
}
