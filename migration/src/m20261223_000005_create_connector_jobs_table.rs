use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            r#"
            CREATE TABLE IF NOT EXISTS connector_jobs (
                id             UUID PRIMARY KEY,
                tenant_id      UUID NOT NULL,
                source         VARCHAR(40) NOT NULL,
                status         VARCHAR(32) NOT NULL,
                rows_total     INT NOT NULL DEFAULT 0,
                rows_ingested  INT NOT NULL DEFAULT 0,
                rows_failed    INT NOT NULL DEFAULT 0,
                error_summary  TEXT,
                started_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
                finished_at    TIMESTAMPTZ,
                created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
                updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
                created_by     UUID,
                updated_by     UUID
            );

            CREATE INDEX IF NOT EXISTS idx_connector_jobs_tenant_started
                ON connector_jobs (tenant_id, started_at DESC);
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS connector_jobs;")
            .await?;
        Ok(())
    }
}
