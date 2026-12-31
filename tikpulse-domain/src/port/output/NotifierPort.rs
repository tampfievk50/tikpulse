use async_trait::async_trait;
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait NotifierPort: Send + Sync {
    async fn send(&self, channel: &str, target: &str, title: &str, body: &str) -> Result<(), DomainError>;
}
