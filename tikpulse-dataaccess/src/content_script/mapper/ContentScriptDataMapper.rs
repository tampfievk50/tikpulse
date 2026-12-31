use sea_orm::Set;
use tikpulse_domain::dto::ContentScript::{ContentScript, PolicyWarning};
use uuid::Uuid;

use crate::content_script::entity::ContentScriptEntity;

pub struct ContentScriptDataMapper;

impl ContentScriptDataMapper {
    pub fn to_domain(m: &ContentScriptEntity::Model) -> ContentScript {
        let policy_warnings =
            serde_json::from_value::<Vec<PolicyWarning>>(m.policy_warnings.clone())
                .unwrap_or_default();
        ContentScript {
            id: m.id,
            tenant_id: m.tenant_id,
            product_id: m.product_id,
            persona: m.persona.clone(),
            dialect: m.dialect.clone(),
            hook_text: m.hook_text.clone(),
            body_text: m.body_text.clone(),
            cta_text: m.cta_text.clone(),
            policy_warnings,
            provider: m.provider.clone(),
            created_at: m.created_at,
        }
    }

    pub fn to_active_model(
        s: &ContentScript,
        actor_id: Option<Uuid>,
    ) -> ContentScriptEntity::ActiveModel {
        ContentScriptEntity::ActiveModel {
            id: Set(s.id),
            tenant_id: Set(s.tenant_id),
            product_id: Set(s.product_id),
            persona: Set(s.persona.clone()),
            dialect: Set(s.dialect.clone()),
            hook_text: Set(s.hook_text.clone()),
            body_text: Set(s.body_text.clone()),
            cta_text: Set(s.cta_text.clone()),
            policy_warnings: Set(
                serde_json::to_value(&s.policy_warnings).unwrap_or_else(|_| serde_json::json!([]))
            ),
            provider: Set(s.provider.clone()),
            created_at: Set(s.created_at),
            updated_at: Set(s.created_at),
            created_by: Set(actor_id),
            updated_by: Set(actor_id),
        }
    }
}
