use async_trait::async_trait;
use tikpulse_domain::dto::ImportRecord::ImportRecord;
use tikpulse_domain::r#enum::DataSource::DataSource;
use tikpulse_domain::r#enum::DomainError::DomainError;

/// Pluggable connector interface for Step 2+:
/// - TikTok Shop Official Affiliate API (VN, scopes 1021508 / 733764)
/// - Kalodata Official REST API
/// - FastMoss authorized exports
#[async_trait]
pub trait DataConnectorPort: Send + Sync {
    fn source(&self) -> DataSource;
    async fn fetch_records(&self) -> Result<Vec<ImportRecord>, DomainError>;
}
