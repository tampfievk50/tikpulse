use async_trait::async_trait;
use chrono::Utc;
use std::sync::Arc;
use uuid::Uuid;

use crate::dto::ConnectorJob::ConnectorJob;
use crate::dto::ImportRecord::ImportRecord;
use crate::dto::Product::Product;
use crate::dto::ProductSnapshot::ProductSnapshot;
use crate::dto::Shop::Shop;
use crate::port::input::IngestionPort::IngestionPort;
use crate::port::input::ScorePort::ScorePort;
use crate::port::output::ConnectorJobRepositoryPort::ConnectorJobRepositoryPort;
use crate::port::output::ProductRepositoryPort::ProductRepositoryPort;
use crate::port::output::SnapshotRepositoryPort::SnapshotRepositoryPort;
use crate::r#enum::DataSource::DataSource;
use crate::r#enum::DomainError::DomainError;

pub struct IngestionService {
    product_repo: Arc<dyn ProductRepositoryPort>,
    snapshot_repo: Arc<dyn SnapshotRepositoryPort>,
    job_repo: Arc<dyn ConnectorJobRepositoryPort>,
    score_service: Arc<dyn ScorePort>,
}

impl IngestionService {
    pub fn new(
        product_repo: Arc<dyn ProductRepositoryPort>,
        snapshot_repo: Arc<dyn SnapshotRepositoryPort>,
        job_repo: Arc<dyn ConnectorJobRepositoryPort>,
        score_service: Arc<dyn ScorePort>,
    ) -> Self {
        Self {
            product_repo,
            snapshot_repo,
            job_repo,
            score_service,
        }
    }
}

#[async_trait]
impl IngestionPort for IngestionService {
    async fn ingest_records(
        &self,
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        source: DataSource,
        records: Vec<ImportRecord>,
        mut errors: Vec<String>,
    ) -> Result<ConnectorJob, DomainError> {
        let now = Utc::now();
        let mut job = ConnectorJob {
            id: Uuid::new_v4(),
            tenant_id,
            source: source.as_str().to_string(),
            status: "running".to_string(),
            rows_total: (records.len() + errors.len()) as i32,
            rows_ingested: 0,
            rows_failed: errors.len() as i32,
            error_summary: None,
            started_at: now,
            finished_at: None,
        };
        self.job_repo.insert(&job, user_id).await?;

        let mut max_date = None;
        for rec in records {
            let shop_id = match (&rec.shop_external_id, &rec.shop_name) {
                (Some(ext_id), Some(name)) if !ext_id.trim().is_empty() => {
                    let shop = Shop {
                        id: Uuid::new_v4(),
                        platform: rec.platform.clone(),
                        region: rec.region.clone(),
                        external_id: ext_id.trim().to_string(),
                        name: name.trim().to_string(),
                        rating: rec.shop_rating,
                        created_at: now,
                        updated_at: now,
                    };
                    match self.product_repo.upsert_shop(&shop).await {
                        Ok(saved) => Some(saved.id),
                        Err(e) => {
                            errors.push(format!("shop {}: {}", ext_id, e));
                            None
                        }
                    }
                }
                _ => None,
            };

            let product = Product {
                id: Uuid::new_v4(),
                shop_id,
                platform: rec.platform.clone(),
                region: rec.region.clone(),
                external_id: rec.external_id.trim().to_string(),
                title: rec.title.trim().to_string(),
                category_path: rec.category_path.clone(),
                image_url: rec.image_url.clone(),
                product_url: rec.product_url.clone(),
                status: "active".to_string(),
                first_seen_at: now,
                created_at: now,
                updated_at: now,
            };

            let saved_product = match self.product_repo.upsert_product(&product).await {
                Ok(p) => p,
                Err(e) => {
                    job.rows_failed += 1;
                    errors.push(format!("product {}: {}", rec.external_id, e));
                    continue;
                }
            };

            let snapshot = ProductSnapshot {
                product_id: saved_product.id,
                snapshot_date: rec.snapshot_date,
                source: source.as_str().to_string(),
                price_vnd: rec.price_vnd,
                commission_pct: rec.commission_pct,
                total_sold: rec.total_sold,
                gmv_vnd_est: rec
                    .gmv_vnd_est
                    .or_else(|| rec.total_sold.map(|s| s * rec.price_vnd)),
                active_creators: rec.active_creators,
                video_count: rec.video_count,
                live_count: rec.live_count,
                ad_share_pct: rec.ad_share_pct,
                stock: rec.stock,
                recorded_at: now,
            };

            match self.snapshot_repo.upsert_snapshot(&snapshot).await {
                Ok(()) => {
                    job.rows_ingested += 1;
                    max_date = Some(match max_date {
                        Some(d) if d > rec.snapshot_date => d,
                        _ => rec.snapshot_date,
                    });
                }
                Err(e) => {
                    job.rows_failed += 1;
                    errors.push(format!("snapshot {}: {}", rec.external_id, e));
                }
            }
        }

        if let Some(score_date) = max_date {
            if let Err(e) = self.score_service.recompute_scores(score_date).await {
                errors.push(format!("recompute_scores: {}", e));
            }
        }

        job.finished_at = Some(Utc::now());
        job.status = if job.rows_failed > 0 && job.rows_ingested == 0 {
            "failed".to_string()
        } else if job.rows_failed > 0 {
            "partial".to_string()
        } else {
            "completed".to_string()
        };
        if !errors.is_empty() {
            let summary = errors.into_iter().take(10).collect::<Vec<_>>().join(" | ");
            job.error_summary = Some(summary);
        }

        self.job_repo.update(&job, user_id).await?;
        Ok(job)
    }

    async fn list_jobs(&self, tenant_id: Uuid, limit: u64) -> Result<Vec<ConnectorJob>, DomainError> {
        self.job_repo.list_by_tenant(tenant_id, limit).await
    }
}
