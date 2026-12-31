use async_trait::async_trait;
use crate::r#enum::DomainError::DomainError;

pub struct GeneratedScriptDraft {
    pub hook_text: String,
    pub body_text: String,
    pub cta_text: String,
    pub provider: String,
}

#[async_trait]
pub trait LlmPort: Send + Sync {
    async fn generate_vn_script(
        &self,
        product_title: &str,
        category: &str,
        price_vnd: Option<i64>,
        commission_pct: Option<f64>,
        persona: &str,
        dialect: &str,
        extra_notes: Option<&str>,
    ) -> Result<GeneratedScriptDraft, DomainError>;
}
