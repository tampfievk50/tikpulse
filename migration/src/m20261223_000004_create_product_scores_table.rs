use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            r#"
            CREATE TABLE IF NOT EXISTS product_scores (
                product_id        UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
                score_date        DATE NOT NULL,
                sold_3d           INT NOT NULL DEFAULT 0,
                sold_7d           INT NOT NULL DEFAULT 0,
                sold_14d          INT NOT NULL DEFAULT 0,
                velocity_score    DOUBLE PRECISION NOT NULL DEFAULT 0,
                margin_score      DOUBLE PRECISION NOT NULL DEFAULT 0,
                saturation_score  DOUBLE PRECISION NOT NULL DEFAULT 0,
                price_fit_score   DOUBLE PRECISION NOT NULL DEFAULT 0,
                quality_score     DOUBLE PRECISION NOT NULL DEFAULT 0,
                opportunity_score DOUBLE PRECISION NOT NULL DEFAULT 0,
                net_comm_vnd      BIGINT NOT NULL DEFAULT 0,
                flags_json        JSONB NOT NULL DEFAULT '[]'::jsonb,
                computed_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
                PRIMARY KEY (product_id, score_date)
            );

            CREATE INDEX IF NOT EXISTS idx_product_scores_rank
                ON product_scores (score_date DESC, opportunity_score DESC);
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS product_scores;")
            .await?;
        Ok(())
    }
}
