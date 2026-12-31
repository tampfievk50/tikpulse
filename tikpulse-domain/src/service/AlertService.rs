use async_trait::async_trait;
use chrono::Utc;
use std::sync::Arc;
use uuid::Uuid;

use crate::dto::AlertRule::{
    AlertDispatchResult, AlertRule, CreateAlertRuleCommand, UpdateAlertRuleCommand,
};
use crate::port::input::AlertPort::AlertPort;
use crate::port::output::AlertRuleRepositoryPort::AlertRuleRepositoryPort;
use crate::port::output::NotifierPort::NotifierPort;
use crate::port::output::ScoreRepositoryPort::ScoreRepositoryPort;
use crate::r#enum::DomainError::DomainError;

pub struct AlertService {
    rule_repo: Arc<dyn AlertRuleRepositoryPort>,
    score_repo: Arc<dyn ScoreRepositoryPort>,
    notifier: Arc<dyn NotifierPort>,
}

impl AlertService {
    pub fn new(
        rule_repo: Arc<dyn AlertRuleRepositoryPort>,
        score_repo: Arc<dyn ScoreRepositoryPort>,
        notifier: Arc<dyn NotifierPort>,
    ) -> Self {
        Self {
            rule_repo,
            score_repo,
            notifier,
        }
    }

    fn validate_channel(channel: &str) -> Result<String, DomainError> {
        let normalized = channel.trim().to_lowercase();
        match normalized.as_str() {
            "telegram" | "lark" | "webhook" => Ok(normalized),
            _ => Err(DomainError::ValidationError(
                "channel must be one of: telegram, lark, webhook".into(),
            )),
        }
    }

    async fn evaluate_and_send(&self, rule: &AlertRule) -> Result<AlertDispatchResult, DomainError> {
        let mut filter = rule.filter.clone();
        filter.page = Some(1);
        filter.page_size = Some(10);
        if filter.sort_by.is_none() {
            filter.sort_by = Some("score".to_string());
        }

        let page = self.score_repo.query_ranked_products(&filter).await?;
        if page.items.is_empty() {
            return Ok(AlertDispatchResult {
                rule_id: rule.id,
                rule_name: rule.name.clone(),
                matched_count: 0,
                sent: false,
                message: "Không có sản phẩm nào khớp điều kiện cảnh báo.".to_string(),
            });
        }

        let mut lines = Vec::new();
        for (idx, item) in page.items.iter().enumerate() {
            let comm = item
                .commission_pct
                .map(|c| format!("{:.0}%", c * 100.0))
                .unwrap_or_else(|| "—".to_string());
            let price = item
                .price_vnd
                .map(|p| format!("{}₫", format_vnd_dots(p)))
                .unwrap_or_else(|| "—".to_string());
            lines.push(format!(
                "{}. {} | Score {:.1} | {} | HH {} ({}₫) | Bán 7d: {} | Creators: {}",
                idx + 1,
                item.title,
                item.opportunity_score,
                price,
                comm,
                format_vnd_dots(item.net_comm_vnd),
                item.sold_7d,
                item.active_creators.unwrap_or(0)
            ));
        }

        let title = format!("[TikPulse VN] Cảnh báo: {}", rule.name);
        let body = format!(
            "Phát hiện {} sản phẩm win phù hợp:\n{}",
            page.total,
            lines.join("\n")
        );

        self.notifier
            .send(&rule.channel, &rule.channel_target, &title, &body)
            .await?;
        self.rule_repo.mark_triggered(rule.id, Utc::now()).await?;

        Ok(AlertDispatchResult {
            rule_id: rule.id,
            rule_name: rule.name.clone(),
            matched_count: page.items.len(),
            sent: true,
            message: body,
        })
    }
}

fn format_vnd_dots(v: i64) -> String {
    let s = v.abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    if v < 0 {
        out.push('-');
    }
    out.chars().rev().collect()
}

#[async_trait]
impl AlertPort for AlertService {
    async fn list_rules(&self, tenant_id: Uuid) -> Result<Vec<AlertRule>, DomainError> {
        self.rule_repo.list_by_tenant(tenant_id).await
    }

    async fn create_rule(
        &self,
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        cmd: CreateAlertRuleCommand,
    ) -> Result<AlertRule, DomainError> {
        if cmd.name.trim().is_empty() {
            return Err(DomainError::ValidationError("Rule name is required".into()));
        }
        if cmd.channel_target.trim().is_empty() {
            return Err(DomainError::ValidationError("channel_target is required".into()));
        }
        let channel = Self::validate_channel(&cmd.channel)?;
        let now = Utc::now();
        let rule = AlertRule {
            id: Uuid::new_v4(),
            tenant_id,
            name: cmd.name.trim().to_string(),
            filter: cmd.filter,
            channel,
            channel_target: cmd.channel_target.trim().to_string(),
            is_active: cmd.is_active.unwrap_or(true),
            last_triggered_at: None,
            created_at: now,
            updated_at: now,
        };
        self.rule_repo.insert(&rule, user_id).await?;
        Ok(rule)
    }

    async fn update_rule(
        &self,
        tenant_id: Uuid,
        rule_id: Uuid,
        user_id: Option<Uuid>,
        cmd: UpdateAlertRuleCommand,
    ) -> Result<AlertRule, DomainError> {
        let mut rule = self
            .rule_repo
            .find_by_id(tenant_id, rule_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("Alert rule {} not found", rule_id)))?;

        if let Some(name) = cmd.name {
            rule.name = name.trim().to_string();
        }
        if let Some(filter) = cmd.filter {
            rule.filter = filter;
        }
        if let Some(channel) = cmd.channel {
            rule.channel = Self::validate_channel(&channel)?;
        }
        if let Some(target) = cmd.channel_target {
            rule.channel_target = target.trim().to_string();
        }
        if let Some(is_active) = cmd.is_active {
            rule.is_active = is_active;
        }
        rule.updated_at = Utc::now();

        self.rule_repo.update(&rule, user_id).await?;
        Ok(rule)
    }

    async fn delete_rule(&self, tenant_id: Uuid, rule_id: Uuid) -> Result<bool, DomainError> {
        self.rule_repo.delete_by_id(tenant_id, rule_id).await
    }

    async fn trigger_rule(&self, tenant_id: Uuid, rule_id: Uuid) -> Result<AlertDispatchResult, DomainError> {
        let rule = self
            .rule_repo
            .find_by_id(tenant_id, rule_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("Alert rule {} not found", rule_id)))?;
        self.evaluate_and_send(&rule).await
    }

    async fn run_all_active_rules(&self) -> Result<Vec<AlertDispatchResult>, DomainError> {
        let rules = self.rule_repo.list_all_active().await?;
        let mut results = Vec::new();
        for rule in rules {
            match self.evaluate_and_send(&rule).await {
                Ok(res) => results.push(res),
                Err(e) => results.push(AlertDispatchResult {
                    rule_id: rule.id,
                    rule_name: rule.name,
                    matched_count: 0,
                    sent: false,
                    message: format!("Lỗi gửi alert: {}", e),
                }),
            }
        }
        Ok(results)
    }
}
