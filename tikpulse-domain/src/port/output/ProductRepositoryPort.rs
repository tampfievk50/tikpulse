use async_trait::async_trait;
use uuid::Uuid;

use crate::dto::Product::Product;
use crate::dto::Shop::Shop;
use crate::r#enum::DomainError::DomainError;

#[async_trait]
pub trait ProductRepositoryPort: Send + Sync {
    async fn upsert_shop(&self, shop: &Shop) -> Result<Shop, DomainError>;
    async fn find_shop_by_id(&self, id: Uuid) -> Result<Option<Shop>, DomainError>;
    async fn upsert_product(&self, product: &Product) -> Result<Product, DomainError>;
    async fn find_product_by_id(&self, id: Uuid) -> Result<Option<Product>, DomainError>;
    async fn list_all_product_ids(&self) -> Result<Vec<(Uuid, Option<Uuid>)>, DomainError>;
    async fn list_categories(&self) -> Result<Vec<String>, DomainError>;
}
