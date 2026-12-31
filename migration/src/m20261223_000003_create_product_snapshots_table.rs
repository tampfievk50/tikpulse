use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            r#"
            CREATE TABLE IF NOT EXISTS product_snapshots (
                product_id      UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
                snapshot_date   DATE NOT NULL,
                source          VARCHAR(40) NOT NULL,
                price_vnd       BIGINT NOT NULL,
                commission_pct  DOUBLE PRECISION,
                total_sold      BIGINT,
                gmv_vnd_est     BIGINT,
                active_creators INT,
                video_count     INT,
                live_count      INT,
                ad_share_pct    DOUBLE PRECISION,
                stock           INT,
                recorded_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
                PRIMARY KEY (product_id, snapshot_date, source)
            ) PARTITION BY RANGE (snapshot_date);

            CREATE TABLE IF NOT EXISTS product_snapshots_2026_11 PARTITION OF product_snapshots
                FOR VALUES FROM ('2026-11-01') TO ('2026-12-01');
            CREATE TABLE IF NOT EXISTS product_snapshots_2026_12 PARTITION OF product_snapshots
                FOR VALUES FROM ('2026-12-01') TO ('2027-01-01');
            CREATE TABLE IF NOT EXISTS product_snapshots_2027_01 PARTITION OF product_snapshots
                FOR VALUES FROM ('2027-01-01') TO ('2027-02-01');
            CREATE TABLE IF NOT EXISTS product_snapshots_2027_02 PARTITION OF product_snapshots
                FOR VALUES FROM ('2027-02-01') TO ('2027-03-01');
            CREATE TABLE IF NOT EXISTS product_snapshots_2027_03 PARTITION OF product_snapshots
                FOR VALUES FROM ('2027-03-01') TO ('2027-04-01');
            CREATE TABLE IF NOT EXISTS product_snapshots_default PARTITION OF product_snapshots DEFAULT;

            CREATE INDEX IF NOT EXISTS idx_snapshots_date ON product_snapshots (snapshot_date DESC);
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS product_snapshots CASCADE;")
            .await?;
        Ok(())
    }
}
