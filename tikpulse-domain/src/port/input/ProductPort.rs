use async_trait::async_trait;
use uuid::Uuid;

use crate::dto::ProductDetail::ProductDetail;
use crate::dto::ProductFilter::ProductFilter;
use crate::dto::ProductSummary::ProductPage;
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait ProductPort: Send + Sync {
    async fn list_products(&self, filter: ProductFilter) -> Result<ProductPage, DomainError>;
    async fn get_product_detail(&self, id: Uuid) -> Result<ProductDetail, DomainError>;
    async fn list_categories(&self) -> Result<Vec<String>, DomainError>;
}
