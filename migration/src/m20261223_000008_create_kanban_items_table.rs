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
                CREATE TABLE IF NOT EXISTS kanban_items (
                    id              UUID PRIMARY KEY,
                    tenant_id       UUID NOT NULL,
                    product_id      UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
                    stage           VARCHAR(40) NOT NULL DEFAULT 'research',
                    assignee_name   VARCHAR(120),
                    notes           TEXT,
                    actual_gmv_vnd  BIGINT NOT NULL DEFAULT 0,
                    actual_comm_vnd BIGINT NOT NULL DEFAULT 0,
                    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
                    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
                    created_by      UUID,
                    updated_by      UUID
                );

                CREATE INDEX IF NOT EXISTS idx_kanban_tenant_stage
                    ON kanban_items (tenant_id, stage, updated_at DESC);
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS kanban_items;")
            .await?;
        Ok(())
    }
}
