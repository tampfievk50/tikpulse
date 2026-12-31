use async_trait::async_trait;
use tracing::error;
use uuid::Uuid;

use tikpulse_domain::dto::ProductFilter::ProductFilter;
use tikpulse_domain::dto::ProductScore::ProductScore;
use tikpulse_domain::dto::ProductSummary::ProductPage;
use tikpulse_domain::port::output::ScoreRepositoryPort::ScoreRepositoryPort;
use tikpulse_domain::r#enum::DomainError::DomainError;

use crate::score::mapper::ScoreDataMapper::ScoreDataMapper;
use crate::score::repository::ScoreSeaOrmRepository::ScoreSeaOrmRepository;

pub struct ScoreRepositoryImpl {
    sea_orm_repo: ScoreSeaOrmRepository,
}

impl ScoreRepositoryImpl {
    pub fn new(sea_orm_repo: ScoreSeaOrmRepository) -> Self {
        Self { sea_orm_repo }
    }
}

#[async_trait]
impl ScoreRepositoryPort for ScoreRepositoryImpl {
    async fn upsert_score(&self, score: &ProductScore) -> Result<(), DomainError> {
        self.sea_orm_repo.upsert(score).await.map_err(|e| {
            error!(error = %e, "Failed to upsert score");
            DomainError::InternalError(e.to_string())
        })
    }

    async fn find_latest_by_product(&self, product_id: Uuid) -> Result<Option<ProductScore>, DomainError> {
        self.sea_orm_repo
            .find_latest_by_product(product_id)
            .await
            .map(|opt| opt.as_ref().map(ScoreDataMapper::to_domain))
            .map_err(|e| {
                error!(error = %e, "Failed to find latest score");
                DomainError::InternalError(e.to_string())
            })
    }

    async fn query_ranked_products(&self, filter: &ProductFilter) -> Result<ProductPage, DomainError> {
        self.sea_orm_repo.query_ranked_products(filter).await.map_err(|e| {
            error!(error = %e, "Failed to query ranked products");
            DomainError::InternalError(e.to_string())
        })
    }
}
