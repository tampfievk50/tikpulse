use async_trait::async_trait;
use chrono::Utc;
use std::sync::Arc;
use uuid::Uuid;

use crate::dto::ContentScript::{ContentScript, GenerateScriptCommand, PolicyCheckResult};
use crate::port::input::ScriptPort::ScriptPort;
use crate::port::output::ContentScriptRepositoryPort::ContentScriptRepositoryPort;
use crate::port::output::LlmPort::LlmPort;
use crate::port::output::ProductRepositoryPort::ProductRepositoryPort;
use crate::port::output::SnapshotRepositoryPort::SnapshotRepositoryPort;
use crate::r#enum::DomainError::DomainError;
use crate::service::PolicyGuardService::PolicyGuardService;

pub struct ScriptService {
    product_repo: Arc<dyn ProductRepositoryPort>,
    snapshot_repo: Arc<dyn SnapshotRepositoryPort>,
    script_repo: Arc<dyn ContentScriptRepositoryPort>,
    llm: Arc<dyn LlmPort>,
}

impl ScriptService {
    pub fn new(
        product_repo: Arc<dyn ProductRepositoryPort>,
        snapshot_repo: Arc<dyn SnapshotRepositoryPort>,
        script_repo: Arc<dyn ContentScriptRepositoryPort>,
        llm: Arc<dyn LlmPort>,
    ) -> Self {
        Self {
            product_repo,
            snapshot_repo,
            script_repo,
            llm,
        }
    }
}

#[async_trait]
impl ScriptPort for ScriptService {
    async fn generate_script(
        &self,
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        cmd: GenerateScriptCommand,
    ) -> Result<ContentScript, DomainError> {
        let product = self
            .product_repo
            .find_product_by_id(cmd.product_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("Product {} not found", cmd.product_id)))?;

        let snapshots = self
            .snapshot_repo
            .list_by_product(cmd.product_id, None, None)
            .await?;
        let latest = snapshots.last();

        let persona = cmd.persona.unwrap_or_else(|| "van_phong".to_string());
        let dialect = cmd.dialect.unwrap_or_else(|| "neutral".to_string());
        let category = product.category_path.as_deref().unwrap_or("Đời sống");

        let draft = self
            .llm
            .generate_vn_script(
                &product.title,
                category,
                latest.map(|s| s.price_vnd),
                latest.and_then(|s| s.commission_pct),
                &persona,
                &dialect,
                cmd.extra_notes.as_deref(),
            )
            .await?;

        let combined = format!("{}\n{}\n{}", draft.hook_text, draft.body_text, draft.cta_text);
        let check = PolicyGuardService::check(&combined);

        let script = ContentScript {
            id: Uuid::new_v4(),
            tenant_id,
            product_id: cmd.product_id,
            persona,
            dialect,
            hook_text: draft.hook_text,
            body_text: draft.body_text,
            cta_text: draft.cta_text,
            policy_warnings: check.warnings,
            provider: draft.provider,
            created_at: Utc::now(),
        };

        self.script_repo.insert(&script, user_id).await?;
        Ok(script)
    }

    async fn list_scripts(
        &self,
        tenant_id: Uuid,
        product_id: Option<Uuid>,
    ) -> Result<Vec<ContentScript>, DomainError> {
        self.script_repo.list_by_tenant(tenant_id, product_id).await
    }

    fn check_policy(&self, text: &str) -> PolicyCheckResult {
        PolicyGuardService::check(text)
    }
}
