use async_trait::async_trait;
use std::sync::Arc;
use uuid::Uuid;

use crate::dto::ProductDetail::ProductDetail;
use crate::dto::ProductFilter::ProductFilter;
use crate::dto::ProductSummary::ProductPage;
use crate::port::input::ProductPort::ProductPort;
use crate::port::output::ProductRepositoryPort::ProductRepositoryPort;
use crate::port::output::ScoreRepositoryPort::ScoreRepositoryPort;
use crate::port::output::SnapshotRepositoryPort::SnapshotRepositoryPort;
use crate::r#enum::DomainError::DomainError;

pub struct ProductService {
    product_repo: Arc<dyn ProductRepositoryPort>,
    snapshot_repo: Arc<dyn SnapshotRepositoryPort>,
    score_repo: Arc<dyn ScoreRepositoryPort>,
}

impl ProductService {
    pub fn new(
        product_repo: Arc<dyn ProductRepositoryPort>,
        snapshot_repo: Arc<dyn SnapshotRepositoryPort>,
        score_repo: Arc<dyn ScoreRepositoryPort>,
    ) -> Self {
        Self {
            product_repo,
            snapshot_repo,
            score_repo,
        }
    }
}

#[async_trait]
impl ProductPort for ProductService {
    async fn list_products(&self, filter: ProductFilter) -> Result<ProductPage, DomainError> {
        self.score_repo.query_ranked_products(&filter).await
    }

    async fn get_product_detail(&self, id: Uuid) -> Result<ProductDetail, DomainError> {
        let product = self
            .product_repo
            .find_product_by_id(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("Product {} not found", id)))?;

        let shop = match product.shop_id {
            Some(shop_id) => self.product_repo.find_shop_by_id(shop_id).await?,
            None => None,
        };

        let latest_score = self.score_repo.find_latest_by_product(id).await?;
        let snapshots = self.snapshot_repo.list_by_product(id, None, None).await?;

        Ok(ProductDetail {
            product,
            shop,
            latest_score,
            snapshots,
        })
    }

    async fn list_categories(&self) -> Result<Vec<String>, DomainError> {
        self.product_repo.list_categories().await
    }
}
