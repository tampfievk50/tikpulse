use async_trait::async_trait;
use tracing::error;
use uuid::Uuid;

use tikpulse_domain::dto::ContentScript::ContentScript;
use tikpulse_domain::port::output::ContentScriptRepositoryPort::ContentScriptRepositoryPort;
use tikpulse_domain::r#enum::DomainError::DomainError;

use crate::content_script::mapper::ContentScriptDataMapper::ContentScriptDataMapper;
use crate::content_script::repository::ContentScriptSeaOrmRepository::ContentScriptSeaOrmRepository;

pub struct ContentScriptRepositoryImpl {
    sea_orm_repo: ContentScriptSeaOrmRepository,
}

impl ContentScriptRepositoryImpl {
    pub fn new(sea_orm_repo: ContentScriptSeaOrmRepository) -> Self {
        Self { sea_orm_repo }
    }
}

#[async_trait]
impl ContentScriptRepositoryPort for ContentScriptRepositoryImpl {
    async fn insert(&self, script: &ContentScript, actor_id: Option<Uuid>) -> Result<(), DomainError> {
        self.sea_orm_repo
            .insert(ContentScriptDataMapper::to_active_model(script, actor_id))
            .await
            .map_err(|e| {
                error!(error = %e, "Failed to insert content script");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn list_by_tenant(
        &self,
        tenant_id: Uuid,
        product_id: Option<Uuid>,
    ) -> Result<Vec<ContentScript>, DomainError> {
        self.sea_orm_repo
            .list_by_tenant(tenant_id, product_id)
            .await
            .map(|rows| rows.iter().map(ContentScriptDataMapper::to_domain).collect())
            .map_err(|e| DomainError::InternalError(e.to_string()))
    }
}
