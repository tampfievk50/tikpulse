use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                CREATE TABLE IF NOT EXISTS alert_rules (
                    id              UUID PRIMARY KEY,
                    tenant_id       UUID NOT NULL,
                    name            VARCHAR(255) NOT NULL,
                    filter_json     JSONB NOT NULL DEFAULT '{}'::jsonb,
                    channel         VARCHAR(32) NOT NULL,
                    channel_target  TEXT NOT NULL,
                    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
                    last_triggered_at TIMESTAMPTZ,
                    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
                    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
                    created_by      UUID,
                    updated_by      UUID
                );

                CREATE INDEX IF NOT EXISTS idx_alert_rules_tenant ON alert_rules (tenant_id, is_active);
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS alert_rules;")
            .await?;
        Ok(())
    }
}
