use async_trait::async_trait;
use chrono::Utc;
use reqwest::Client;
use serde_json::{json, Value};

use crate::connector::DataConnectorPort::DataConnectorPort;
use tikpulse_domain::dto::ImportRecord::ImportRecord;
use tikpulse_domain::r#enum::DataSource::DataSource;
use tikpulse_domain::r#enum::DomainError::DomainError;

/// Official Kalodata REST API connector for Vietnam market.
/// Required env vars:
/// - KALODATA_API_KEY
/// Optional:
/// - KALODATA_API_BASE (default: https://api.kalodata.com)
pub struct KalodataApiConnector {
    client: Client,
}

impl Default for KalodataApiConnector {
    fn default() -> Self {
        Self::new()
    }
}

impl KalodataApiConnector {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    fn parse_items(payload: &Value) -> Vec<ImportRecord> {
        let today = Utc::now().date_naive();
        let list = payload
            .pointer("/data/list")
            .or_else(|| payload.pointer("/data/products"))
            .or_else(|| payload.get("data"))
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        list.into_iter()
            .filter_map(|item| {
                let external_id = item
                    .get("product_id")
                    .or_else(|| item.get("id"))?
                    .as_str()
                    .map(String::from)
                    .or_else(|| item.get("product_id").and_then(|v| v.as_i64()).map(|n| n.to_string()))?;
                let title = item
                    .get("product_title")
                    .or_else(|| item.get("title"))?
                    .as_str()?
                    .to_string();
                let price_vnd = item
                    .get("price_vnd")
                    .or_else(|| item.get("price"))
                    .and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f.round() as i64)))?;
                if price_vnd <= 0 {
                    return None;
                }
                let commission_pct = item
                    .get("commission_rate")
                    .or_else(|| item.get("commission_pct"))
                    .and_then(|v| v.as_f64())
                    .map(|r| if r > 1.0 { r / 100.0 } else { r });

                Some(ImportRecord {
                    platform: "tiktok_shop".to_string(),
                    region: "VN".to_string(),
                    external_id,
                    title,
                    category_path: item.get("category").and_then(|v| v.as_str()).map(String::from),
                    image_url: item.get("image_url").and_then(|v| v.as_str()).map(String::from),
                    product_url: item.get("product_url").and_then(|v| v.as_str()).map(String::from),
                    shop_external_id: item.get("shop_id").and_then(|v| v.as_str()).map(String::from),
                    shop_name: item.get("shop_name").and_then(|v| v.as_str()).map(String::from),
                    shop_rating: item.get("shop_rating").and_then(|v| v.as_f64()),
                    snapshot_date: today,
                    price_vnd,
                    commission_pct,
                    total_sold: item.get("total_sold").or_else(|| item.get("sales")).and_then(|v| v.as_i64()),
                    gmv_vnd_est: item.get("gmv_vnd").or_else(|| item.get("gmv")).and_then(|v| v.as_i64()),
                    active_creators: item.get("creator_count").and_then(|v| v.as_i64()).map(|n| n as i32),
                    video_count: item.get("video_count").and_then(|v| v.as_i64()).map(|n| n as i32),
                    live_count: item.get("live_count").and_then(|v| v.as_i64()).map(|n| n as i32),
                    ad_share_pct: item.get("ad_share_pct").and_then(|v| v.as_f64()),
                    stock: item.get("stock").and_then(|v| v.as_i64()).map(|n| n as i32),
                })
            })
            .collect()
    }
}

#[async_trait]
impl DataConnectorPort for KalodataApiConnector {
    fn source(&self) -> DataSource {
        DataSource::KalodataApi
    }

    async fn fetch_records(&self) -> Result<Vec<ImportRecord>, DomainError> {
        let api_key = std::env::var("KALODATA_API_KEY").map_err(|_| {
            DomainError::ValidationError(
                "Chưa cấu hình KALODATA_API_KEY trong .env (dùng Import CSV hoặc bổ sung key để sync tự động)".into(),
            )
        })?;
        let base = std::env::var("KALODATA_API_BASE")
            .unwrap_or_else(|_| "https://api.kalodata.com".to_string());

        let url = format!("{}/v1/products/query", base.trim_end_matches('/'));
        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", api_key))
            .json(&json!({
                "region": "VN",
                "page_no": 1,
                "page_size": 50,
                "order_by": "gmv_desc"
            }))
            .send()
            .await
            .map_err(|e| DomainError::InternalError(format!("Kalodata API request failed: {}", e)))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(DomainError::InternalError(format!(
                "Kalodata API returned {}: {}",
                status, text
            )));
        }

        let payload: Value = resp
            .json()
            .await
            .map_err(|e| DomainError::InternalError(format!("Invalid Kalodata API JSON: {}", e)))?;

        Ok(Self::parse_items(&payload))
    }
}
