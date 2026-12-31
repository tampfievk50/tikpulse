use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::dto::AlertRule::AlertRule;
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait AlertRuleRepositoryPort: Send + Sync {
    async fn insert(&self, rule: &AlertRule, actor_id: Option<Uuid>) -> Result<(), DomainError>;
    async fn update(&self, rule: &AlertRule, actor_id: Option<Uuid>) -> Result<(), DomainError>;
    async fn find_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<AlertRule>, DomainError>;
    async fn list_by_tenant(&self, tenant_id: Uuid) -> Result<Vec<AlertRule>, DomainError>;
    async fn list_all_active(&self) -> Result<Vec<AlertRule>, DomainError>;
    async fn mark_triggered(&self, id: Uuid, triggered_at: DateTime<Utc>) -> Result<(), DomainError>;
    async fn delete_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<bool, DomainError>;
}
