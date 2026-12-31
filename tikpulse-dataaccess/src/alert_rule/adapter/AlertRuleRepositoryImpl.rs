use async_trait::async_trait;
use chrono::{DateTime, Utc};
use tracing::error;
use uuid::Uuid;

use tikpulse_domain::dto::AlertRule::AlertRule;
use tikpulse_domain::port::output::AlertRuleRepositoryPort::AlertRuleRepositoryPort;
use tikpulse_domain::r#enum::DomainError::DomainError;

use crate::alert_rule::mapper::AlertRuleDataMapper::AlertRuleDataMapper;
use crate::alert_rule::repository::AlertRuleSeaOrmRepository::AlertRuleSeaOrmRepository;

pub struct AlertRuleRepositoryImpl {
    sea_orm_repo: AlertRuleSeaOrmRepository,
}

impl AlertRuleRepositoryImpl {
    pub fn new(sea_orm_repo: AlertRuleSeaOrmRepository) -> Self {
        Self { sea_orm_repo }
    }
}

#[async_trait]
impl AlertRuleRepositoryPort for AlertRuleRepositoryImpl {
    async fn insert(&self, rule: &AlertRule, actor_id: Option<Uuid>) -> Result<(), DomainError> {
        self.sea_orm_repo
            .insert(AlertRuleDataMapper::to_active_model(rule, actor_id, true))
            .await
            .map_err(|e| {
                error!(error = %e, "Failed to insert alert rule");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn update(&self, rule: &AlertRule, actor_id: Option<Uuid>) -> Result<(), DomainError> {
        self.sea_orm_repo
            .update(AlertRuleDataMapper::to_active_model(rule, actor_id, false))
            .await
            .map_err(|e| {
                error!(error = %e, "Failed to update alert rule");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn find_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<AlertRule>, DomainError> {
        self.sea_orm_repo
            .find_by_id(tenant_id, id)
            .await
            .map(|opt| opt.as_ref().map(AlertRuleDataMapper::to_domain))
            .map_err(|e| DomainError::InternalError(e.to_string()))
    }

    async fn list_by_tenant(&self, tenant_id: Uuid) -> Result<Vec<AlertRule>, DomainError> {
        self.sea_orm_repo
            .list_by_tenant(tenant_id)
            .await
            .map(|rows| rows.iter().map(AlertRuleDataMapper::to_domain).collect())
            .map_err(|e| DomainError::InternalError(e.to_string()))
    }

    async fn list_all_active(&self) -> Result<Vec<AlertRule>, DomainError> {
        self.sea_orm_repo
            .list_all_active()
            .await
            .map(|rows| rows.iter().map(AlertRuleDataMapper::to_domain).collect())
            .map_err(|e| DomainError::InternalError(e.to_string()))
    }

    async fn mark_triggered(&self, id: Uuid, triggered_at: DateTime<Utc>) -> Result<(), DomainError> {
        self.sea_orm_repo
            .mark_triggered(id, triggered_at)
            .await
            .map_err(|e| DomainError::InternalError(e.to_string()))
    }

    async fn delete_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<bool, DomainError> {
        self.sea_orm_repo
            .delete_by_id(tenant_id, id)
            .await
            .map_err(|e| DomainError::InternalError(e.to_string()))
    }
}
