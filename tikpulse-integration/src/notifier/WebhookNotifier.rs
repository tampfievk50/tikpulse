use async_trait::async_trait;
use reqwest::Client;
use serde_json::json;
use tracing::info;

use tikpulse_domain::port::output::NotifierPort::NotifierPort;
use tikpulse_domain::r#enum::DomainError::DomainError;

/// Sends alert notifications to Telegram Bot API, Lark/Feishu Webhook, or generic Webhook.
/// For Telegram: set `TELEGRAM_BOT_TOKEN` in `.env` and pass `chat_id` as `target`.
/// For Lark / Webhook: pass the full webhook URL as `target`.
pub struct WebhookNotifier {
    client: Client,
}

impl Default for WebhookNotifier {
    fn default() -> Self {
        Self::new()
    }
}

impl WebhookNotifier {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }
}

#[async_trait]
impl NotifierPort for WebhookNotifier {
    async fn send(&self, channel: &str, target: &str, title: &str, body: &str) -> Result<(), DomainError> {
        let full_text = format!("{}\n\n{}", title, body);

        match channel {
            "telegram" => {
                let bot_token = match std::env::var("TELEGRAM_BOT_TOKEN") {
                    Ok(t) if !t.trim().is_empty() => t,
                    _ => {
                        info!(target = %target, title = %title, "TELEGRAM_BOT_TOKEN not set — dry-run alert logged");
                        return Ok(());
                    }
                };
                let url = format!("https://api.telegram.org/bot{}/sendMessage", bot_token);
                let resp = self
                    .client
                    .post(&url)
                    .json(&json!({
                        "chat_id": target,
                        "text": full_text,
                        "disable_web_page_preview": true
                    }))
                    .send()
                    .await
                    .map_err(|e| DomainError::InternalError(format!("Telegram send failed: {}", e)))?;
                if !resp.status().is_success() {
                    let msg = resp.text().await.unwrap_or_default();
                    return Err(DomainError::InternalError(format!("Telegram error: {}", msg)));
                }
                Ok(())
            }
            "lark" => {
                let resp = self
                    .client
                    .post(target)
                    .json(&json!({
                        "msg_type": "text",
                        "content": { "text": full_text }
                    }))
                    .send()
                    .await
                    .map_err(|e| DomainError::InternalError(format!("Lark send failed: {}", e)))?;
                if !resp.status().is_success() {
                    let msg = resp.text().await.unwrap_or_default();
                    return Err(DomainError::InternalError(format!("Lark error: {}", msg)));
                }
                Ok(())
            }
            "webhook" => {
                let resp = self
                    .client
                    .post(target)
                    .json(&json!({
                        "title": title,
                        "body": body,
                        "channel": "tikpulse_vn"
                    }))
                    .send()
                    .await
                    .map_err(|e| DomainError::InternalError(format!("Webhook send failed: {}", e)))?;
                if !resp.status().is_success() {
                    let msg = resp.text().await.unwrap_or_default();
                    return Err(DomainError::InternalError(format!("Webhook error: {}", msg)));
                }
                Ok(())
            }
            other => Err(DomainError::ValidationError(format!("Unsupported channel: {}", other))),
        }
    }
}
