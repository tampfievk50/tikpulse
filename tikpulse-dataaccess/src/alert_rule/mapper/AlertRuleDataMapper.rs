use sea_orm::{NotSet, Set};
use tikpulse_domain::dto::AlertRule::AlertRule;
use tikpulse_domain::dto::ProductFilter::ProductFilter;
use uuid::Uuid;

use crate::alert_rule::entity::AlertRuleEntity;

pub struct AlertRuleDataMapper;

impl AlertRuleDataMapper {
    pub fn to_domain(m: &AlertRuleEntity::Model) -> AlertRule {
        let filter = serde_json::from_value::<ProductFilter>(m.filter_json.clone()).unwrap_or_default();
        AlertRule {
            id: m.id,
            tenant_id: m.tenant_id,
            name: m.name.clone(),
            filter,
            channel: m.channel.clone(),
            channel_target: m.channel_target.clone(),
            is_active: m.is_active,
            last_triggered_at: m.last_triggered_at,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }

    pub fn to_active_model(rule: &AlertRule, actor_id: Option<Uuid>, is_insert: bool) -> AlertRuleEntity::ActiveModel {
        AlertRuleEntity::ActiveModel {
            id: Set(rule.id),
            tenant_id: Set(rule.tenant_id),
            name: Set(rule.name.clone()),
            filter_json: Set(serde_json::to_value(&rule.filter).unwrap_or_else(|_| serde_json::json!({}))),
            channel: Set(rule.channel.clone()),
            channel_target: Set(rule.channel_target.clone()),
            is_active: Set(rule.is_active),
            last_triggered_at: Set(rule.last_triggered_at),
            created_at: Set(rule.created_at),
            updated_at: Set(rule.updated_at),
            created_by: if is_insert { Set(actor_id) } else { NotSet },
            updated_by: Set(actor_id),
        }
    }
}
