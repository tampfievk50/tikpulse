use async_trait::async_trait;
use chrono::Utc;
use hmac::{Hmac, Mac};
use reqwest::Client;
use serde_json::{json, Value};
use sha2::Sha256;
use std::collections::BTreeMap;

use crate::connector::DataConnectorPort::DataConnectorPort;
use tikpulse_domain::dto::ImportRecord::ImportRecord;
use tikpulse_domain::r#enum::DataSource::DataSource;
use tikpulse_domain::r#enum::DomainError::DomainError;

type HmacSha256 = Hmac<Sha256>;

/// Official TikTok Shop Partner API connector for Vietnam (VN).
/// Uses authorized Creator Affiliate API (scope 1021508: Read Creator Affiliate Collaborations).
/// Required env vars:
/// - TIKTOK_APP_KEY
/// - TIKTOK_APP_SECRET
/// - TIKTOK_ACCESS_TOKEN
/// Optional:
/// - TIKTOK_API_BASE (default: https://open-api.tiktokglobalshop.com)
/// - TIKTOK_SEARCH_KEYWORD
pub struct TiktokAffiliateConnector {
    client: Client,
}

impl Default for TiktokAffiliateConnector {
    fn default() -> Self {
        Self::new()
    }
}

impl TiktokAffiliateConnector {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    /// Official TikTok Shop Partner API v2 HMAC-SHA256 request signature.
    pub fn sign_request(
        app_secret: &str,
        path: &str,
        params: &BTreeMap<String, String>,
        body: &str,
    ) -> Result<String, DomainError> {
        let mut input = String::new();
        input.push_str(app_secret);
        input.push_str(path);
        for (k, v) in params {
            if k == "sign" || k == "access_token" {
                continue;
            }
            input.push_str(k);
            input.push_str(v);
        }
        input.push_str(body);
        input.push_str(app_secret);

        let mut mac = HmacSha256::new_from_slice(app_secret.as_bytes())
            .map_err(|e| DomainError::InternalError(format!("HMAC key error: {}", e)))?;
        mac.update(input.as_bytes());
        Ok(hex::encode(mac.finalize().into_bytes()))
    }

    fn parse_response_items(payload: &Value) -> Vec<ImportRecord> {
        let today = Utc::now().date_naive();
        let products = payload
            .pointer("/data/products")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        products
            .into_iter()
            .filter_map(|item| {
                let external_id = item.get("id").or_else(|| item.get("product_id"))?.as_str()?.to_string();
                let title = item.get("title")?.as_str()?.to_string();
                let price_vnd = item
                    .pointer("/price/minimum_amount")
                    .or_else(|| item.pointer("/price_info/minimum_price"))
                    .and_then(|v| {
                        v.as_i64().or_else(|| {
                            v.as_str()
                                .and_then(|s| s.parse::<f64>().ok())
                                .map(|f| f.round() as i64)
                        })
                    })
                    .unwrap_or(0);
                if price_vnd <= 0 {
                    return None;
                }

                let commission_pct = item
                    .pointer("/commission/rate")
                    .and_then(|v| v.as_f64())
                    .map(|r| if r > 1.0 { r / 100.0 } else { r });

                Some(ImportRecord {
                    platform: "tiktok_shop".to_string(),
                    region: "VN".to_string(),
                    external_id,
                    title,
                    category_path: item.pointer("/category_chains/0/local_name").and_then(|v| v.as_str()).map(String::from),
                    image_url: item.pointer("/main_image_url").and_then(|v| v.as_str()).map(String::from),
                    product_url: item.pointer("/detail_link").and_then(|v| v.as_str()).map(String::from),
                    shop_external_id: item.pointer("/shop/id").and_then(|v| v.as_str()).map(String::from),
                    shop_name: item.pointer("/shop/name").and_then(|v| v.as_str()).map(String::from),
                    shop_rating: item.pointer("/shop/rating").and_then(|v| v.as_f64()),
                    snapshot_date: today,
                    price_vnd,
                    commission_pct,
                    total_sold: item.get("units_sold").and_then(|v| v.as_i64()),
                    gmv_vnd_est: None,
                    active_creators: None,
                    video_count: None,
                    live_count: None,
                    ad_share_pct: None,
                    stock: item.get("inventory").and_then(|v| v.as_i64()).map(|n| n as i32),
                })
            })
            .collect()
    }
}

#[async_trait]
impl DataConnectorPort for TiktokAffiliateConnector {
    fn source(&self) -> DataSource {
        DataSource::TiktokAffiliateApi
    }

    async fn fetch_records(&self) -> Result<Vec<ImportRecord>, DomainError> {
        let app_key = std::env::var("TIKTOK_APP_KEY").map_err(|_| {
            DomainError::ValidationError(
                "Chưa cấu hình TIKTOK_APP_KEY, TIKTOK_APP_SECRET, TIKTOK_ACCESS_TOKEN trong .env".into(),
            )
        })?;
        let app_secret = std::env::var("TIKTOK_APP_SECRET").map_err(|_| {
            DomainError::ValidationError("Chưa cấu hình TIKTOK_APP_SECRET trong .env".into())
        })?;
        let access_token = std::env::var("TIKTOK_ACCESS_TOKEN").map_err(|_| {
            DomainError::ValidationError("Chưa cấu hình TIKTOK_ACCESS_TOKEN trong .env".into())
        })?;
        let base = std::env::var("TIKTOK_API_BASE")
            .unwrap_or_else(|_| "https://open-api.tiktokglobalshop.com".to_string());
        let keyword = std::env::var("TIKTOK_SEARCH_KEYWORD").unwrap_or_default();

        let path = "/affiliate_creator/202405/open_collaborations/products/search";
        let timestamp = Utc::now().timestamp().to_string();

        let mut params = BTreeMap::new();
        params.insert("app_key".to_string(), app_key);
        params.insert("timestamp".to_string(), timestamp);
        params.insert("page_size".to_string(), "50".to_string());

        let body_json = if keyword.trim().is_empty() {
            json!({}).to_string()
        } else {
            json!({ "title_keywords": [keyword] }).to_string()
        };

        let sign = Self::sign_request(&app_secret, path, &params, &body_json)?;
        params.insert("sign".to_string(), sign);

        let url = format!("{}{}", base.trim_end_matches('/'), path);
        let resp = self
            .client
            .post(&url)
            .query(&params)
            .header("x-tts-access-token", access_token)
            .header("Content-Type", "application/json")
            .body(body_json)
            .send()
            .await
            .map_err(|e| DomainError::InternalError(format!("TikTok API request failed: {}", e)))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(DomainError::InternalError(format!(
                "TikTok API returned {}: {}",
                status, text
            )));
        }

        let payload: Value = resp
            .json()
            .await
            .map_err(|e| DomainError::InternalError(format!("Invalid TikTok API JSON: {}", e)))?;

        Ok(Self::parse_response_items(&payload))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_tiktok_request_deterministically() {
        let mut params = BTreeMap::new();
        params.insert("app_key".to_string(), "abc123".to_string());
        params.insert("timestamp".to_string(), "1700000000".to_string());
        let s1 = TiktokAffiliateConnector::sign_request("secret", "/path", &params, "{}").unwrap();
        let s2 = TiktokAffiliateConnector::sign_request("secret", "/path", &params, "{}").unwrap();
        assert_eq!(s1, s2);
        assert_eq!(s1.len(), 64);
    }
}
