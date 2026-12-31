use async_trait::async_trait;
use uuid::Uuid;

use crate::dto::ContentScript::{ContentScript, GenerateScriptCommand, PolicyCheckResult};
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait ScriptPort: Send + Sync {
    async fn generate_script(
        &self,
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        cmd: GenerateScriptCommand,
    ) -> Result<ContentScript, DomainError>;
    async fn list_scripts(
        &self,
        tenant_id: Uuid,
        product_id: Option<Uuid>,
    ) -> Result<Vec<ContentScript>, DomainError>;
    fn check_policy(&self, text: &str) -> PolicyCheckResult;
}
