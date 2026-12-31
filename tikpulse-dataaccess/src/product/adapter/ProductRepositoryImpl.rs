use async_trait::async_trait;
use tracing::error;
use uuid::Uuid;

use tikpulse_domain::dto::Product::Product;
use tikpulse_domain::dto::Shop::Shop;
use tikpulse_domain::port::output::ProductRepositoryPort::ProductRepositoryPort;
use tikpulse_domain::r#enum::DomainError::DomainError;

use crate::product::mapper::ProductDataMapper::ProductDataMapper;
use crate::product::repository::ProductSeaOrmRepository::ProductSeaOrmRepository;

pub struct ProductRepositoryImpl {
    sea_orm_repo: ProductSeaOrmRepository,
}

impl ProductRepositoryImpl {
    pub fn new(sea_orm_repo: ProductSeaOrmRepository) -> Self {
        Self { sea_orm_repo }
    }
}

#[async_trait]
impl ProductRepositoryPort for ProductRepositoryImpl {
    async fn upsert_shop(&self, shop: &Shop) -> Result<Shop, DomainError> {
        self.sea_orm_repo
            .upsert_shop(shop)
            .await
            .map(|m| ProductDataMapper::shop_to_domain(&m))
            .map_err(|e| {
                error!(error = %e, "Failed to upsert shop");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn find_shop_by_id(&self, id: Uuid) -> Result<Option<Shop>, DomainError> {
        self.sea_orm_repo
            .find_shop_by_id(id)
            .await
            .map(|opt| opt.as_ref().map(ProductDataMapper::shop_to_domain))
            .map_err(|e| {
                error!(error = %e, "Failed to find shop");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn upsert_product(&self, product: &Product) -> Result<Product, DomainError> {
        self.sea_orm_repo
            .upsert_product(product)
            .await
            .map(|m| ProductDataMapper::product_to_domain(&m))
            .map_err(|e| {
                error!(error = %e, "Failed to upsert product");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn find_product_by_id(&self, id: Uuid) -> Result<Option<Product>, DomainError> {
        self.sea_orm_repo
            .find_product_by_id(id)
            .await
            .map(|opt| opt.as_ref().map(ProductDataMapper::product_to_domain))
            .map_err(|e| {
                error!(error = %e, "Failed to find product");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn list_all_product_ids(&self) -> Result<Vec<(Uuid, Option<Uuid>)>, DomainError> {
        self.sea_orm_repo.list_all_product_ids().await.map_err(|e| {
            error!(error = %e, "Failed to list product ids");
            DomainError::InternalError(e.to_string())
        })
    }

    async fn list_categories(&self) -> Result<Vec<String>, DomainError> {
        self.sea_orm_repo.list_categories().await.map_err(|e| {
            error!(error = %e, "Failed to list categories");
            DomainError::InternalError(e.to_string())
        })
    }
}
