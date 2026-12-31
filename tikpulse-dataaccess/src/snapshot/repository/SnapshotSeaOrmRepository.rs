use chrono::NaiveDate;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, EntityTrait, QueryFilter,
    QueryOrder, Statement,
};
use tikpulse_domain::dto::ProductSnapshot::ProductSnapshot;
use uuid::Uuid;

use crate::snapshot::entity::ProductSnapshotEntity;

pub struct SnapshotSeaOrmRepository {
    db: DatabaseConnection,
}

impl SnapshotSeaOrmRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn upsert(&self, s: &ProductSnapshot) -> Result<(), sea_orm::DbErr> {
        let stmt = Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"
            INSERT INTO product_snapshots (
                product_id, snapshot_date, source, price_vnd, commission_pct, total_sold,
                gmv_vnd_est, active_creators, video_count, live_count, ad_share_pct, stock, recorded_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, now())
            ON CONFLICT (product_id, snapshot_date, source) DO UPDATE SET
                price_vnd = EXCLUDED.price_vnd,
                commission_pct = COALESCE(EXCLUDED.commission_pct, product_snapshots.commission_pct),
                total_sold = COALESCE(EXCLUDED.total_sold, product_snapshots.total_sold),
                gmv_vnd_est = COALESCE(EXCLUDED.gmv_vnd_est, product_snapshots.gmv_vnd_est),
                active_creators = COALESCE(EXCLUDED.active_creators, product_snapshots.active_creators),
                video_count = COALESCE(EXCLUDED.video_count, product_snapshots.video_count),
                live_count = COALESCE(EXCLUDED.live_count, product_snapshots.live_count),
                ad_share_pct = COALESCE(EXCLUDED.ad_share_pct, product_snapshots.ad_share_pct),
                stock = COALESCE(EXCLUDED.stock, product_snapshots.stock),
                recorded_at = now()
            "#,
            vec![
                s.product_id.into(),
                s.snapshot_date.into(),
                s.source.clone().into(),
                s.price_vnd.into(),
                s.commission_pct.into(),
                s.total_sold.into(),
                s.gmv_vnd_est.into(),
                s.active_creators.into(),
                s.video_count.into(),
                s.live_count.into(),
                s.ad_share_pct.into(),
                s.stock.into(),
            ],
        );

        self.db.execute(stmt).await?;
        Ok(())
    }

    pub async fn list_by_product(
        &self,
        product_id: Uuid,
        from_date: Option<NaiveDate>,
        to_date: Option<NaiveDate>,
    ) -> Result<Vec<ProductSnapshotEntity::Model>, sea_orm::DbErr> {
        let mut query = ProductSnapshotEntity::Entity::find()
            .filter(ProductSnapshotEntity::Column::ProductId.eq(product_id));

        if let Some(f) = from_date {
            query = query.filter(ProductSnapshotEntity::Column::SnapshotDate.gte(f));
        }
        if let Some(t) = to_date {
            query = query.filter(ProductSnapshotEntity::Column::SnapshotDate.lte(t));
        }

        query
            .order_by_asc(ProductSnapshotEntity::Column::SnapshotDate)
            .all(&self.db)
            .await
    }
}
