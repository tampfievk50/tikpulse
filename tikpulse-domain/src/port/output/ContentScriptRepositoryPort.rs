use async_trait::async_trait;
use uuid::Uuid;

use crate::dto::ContentScript::ContentScript;
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait ContentScriptRepositoryPort: Send + Sync {
    async fn insert(&self, script: &ContentScript, actor_id: Option<Uuid>) -> Result<(), DomainError>;
    async fn list_by_tenant(
        &self,
        tenant_id: Uuid,
        product_id: Option<Uuid>,
    ) -> Result<Vec<ContentScript>, DomainError>;
}
