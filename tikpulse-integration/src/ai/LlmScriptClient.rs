use async_trait::async_trait;
use reqwest::Client;
use serde_json::{json, Value};

use tikpulse_domain::port::output::LlmPort::{GeneratedScriptDraft, LlmPort};
use tikpulse_domain::r#enum::DomainError::DomainError;

/// Calls an OpenAI-compatible chat completions endpoint when `LLM_API_KEY` is configured.
/// Otherwise falls back cleanly to a structured Vietnamese Affiliate script template
/// so Content Lab + Policy Guard work out of the box locally.
pub struct LlmScriptClient {
    client: Client,
}

impl Default for LlmScriptClient {
    fn default() -> Self {
        Self::new()
    }
}

impl LlmScriptClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    fn fallback_template(
        product_title: &str,
        category: &str,
        price_vnd: Option<i64>,
        persona: &str,
        dialect: &str,
    ) -> GeneratedScriptDraft {
        let pronoun = match persona {
            "me_bim" => "các mom",
            "sinh_vien" => "mấy bạn sinh viên",
            "chuyen_gia" => "anh chị",
            _ => "mọi người",
        };
        let greeting = match dialect {
            "south" => format!("Ê {}, nay tui mới test thử cái này hay quá chừng!", pronoun),
            "north" => format!("Chào {}, dạo này mình dùng thử món này thấy tiện thực sự!", pronoun),
            _ => format!("{} ơi, nếu đang tìm đồ {} tiện gọn thì xem hết video này nhé!", pronoun, category),
        };
        let price_line = price_vnd
            .map(|p| format!("Giá đang tầm {}₫, rất dễ chốt để dùng thử.", p))
            .unwrap_or_else(|| "Giá đợt này đang khá mềm trong giỏ hàng.".to_string());

        let hook_text = format!("{} Chỉ mất 15 giây xem '{}' giải quyết vấn đề mỗi ngày ra sao.", greeting, product_title);
        let body_text = format!(
            "1. Vấn đề: Trước đây mình mất khá nhiều thời gian với dòng cũ vì bất tiện.\n\
             2. Trải nghiệm thực tế: Từ lúc chuyển sang '{}', điểm mình thích nhất là thao tác nhanh, gọn và dễ vệ sinh/bảo quản.\n\
             3. Mức giá & lưu ý: {} Lưu ý hiệu quả tùy nhu cầu và cách dùng thực tế của mỗi người.",
            product_title, price_line
        );
        let cta_text = "Bấm ngay giỏ hàng góc trái màn hình để xem giá ưu đãi hôm nay và kiểm tra số lượng tồn kho nhé!".to_string();

        GeneratedScriptDraft {
            hook_text,
            body_text,
            cta_text,
            provider: "template_vn".to_string(),
        }
    }
}

#[async_trait]
impl LlmPort for LlmScriptClient {
    async fn generate_vn_script(
        &self,
        product_title: &str,
        category: &str,
        price_vnd: Option<i64>,
        commission_pct: Option<f64>,
        persona: &str,
        dialect: &str,
        extra_notes: Option<&str>,
    ) -> Result<GeneratedScriptDraft, DomainError> {
        let api_key = match std::env::var("LLM_API_KEY") {
            Ok(k) if !k.trim().is_empty() => k,
            _ => {
                return Ok(Self::fallback_template(
                    product_title,
                    category,
                    price_vnd,
                    persona,
                    dialect,
                ));
            }
        };

        let base = std::env::var("LLM_API_BASE")
            .unwrap_or_else(|_| "https://api.openai.com/v1".to_string());
        let model = std::env::var("LLM_MODEL").unwrap_or_else(|_| "gpt-4o-mini".to_string());

        let prompt = format!(
            "Hãy viết kịch bản video ngắn TikTok Shop Affiliate (30-45 giây) bằng tiếng Việt.\n\
             - Sản phẩm: {product_title}\n\
             - Ngành hàng: {category}\n\
             - Giá VND: {:?}\n\
             - Hoa hồng: {:?}\n\
             - Persona: {persona}\n\
             - Giọng điệu vùng miền: {dialect}\n\
             - Ghi chú thêm: {:?}\n\
             Yêu cầu TUÂN THỦ chính sách TikTok Shop VN: KHÔNG dùng 'chữa khỏi', 'trị dứt điểm', '100%', 'inbox zalo', 'số 1 Việt Nam'.\n\
             Trả về đúng JSON: {{\"hook_text\": \"...\", \"body_text\": \"...\", \"cta_text\": \"...\"}}",
            price_vnd, commission_pct, extra_notes
        );

        let url = format!("{}/chat/completions", base.trim_end_matches('/'));
        let resp = self
            .client
            .post(&url)
            .bearer_auth(api_key)
            .json(&json!({
                "model": model,
                "response_format": { "type": "json_object" },
                "messages": [
                    { "role": "system", "content": "Bạn là chuyên gia kịch bản TikTok Shop Affiliate Việt Nam." },
                    { "role": "user", "content": prompt }
                ]
            }))
            .send()
            .await
            .map_err(|e| DomainError::InternalError(format!("LLM request failed: {}", e)))?;

        if !resp.status().is_success() {
            return Ok(Self::fallback_template(
                product_title,
                category,
                price_vnd,
                persona,
                dialect,
            ));
        }

        let payload: Value = resp
            .json()
            .await
            .map_err(|e| DomainError::InternalError(format!("Invalid LLM JSON: {}", e)))?;
        let content = payload
            .pointer("/choices/0/message/content")
            .and_then(|v| v.as_str())
            .unwrap_or("{}");
        let parsed: Value = serde_json::from_str(content).unwrap_or_default();

        Ok(GeneratedScriptDraft {
            hook_text: parsed.get("hook_text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            body_text: parsed.get("body_text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            cta_text: parsed.get("cta_text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            provider: model,
        })
    }
}
