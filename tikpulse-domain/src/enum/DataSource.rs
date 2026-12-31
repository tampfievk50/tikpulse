use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DataSource {
    CsvImport,
    TiktokAffiliateApi,
    KalodataApi,
    FastmossExport,
}

impl DataSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            DataSource::CsvImport => "csv_import",
            DataSource::TiktokAffiliateApi => "tiktok_affiliate_api",
            DataSource::KalodataApi => "kalodata_api",
            DataSource::FastmossExport => "fastmoss_export",
        }
    }

    pub fn from_str_lossy(value: &str) -> Self {
        match value.trim().to_lowercase().as_str() {
            "tiktok_affiliate_api" | "tiktok_api" => DataSource::TiktokAffiliateApi,
            "kalodata_api" | "kalodata" => DataSource::KalodataApi,
            "fastmoss_export" | "fastmoss" => DataSource::FastmossExport,
            _ => DataSource::CsvImport,
        }
    }
}
