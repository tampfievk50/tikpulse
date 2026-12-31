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
                CREATE TABLE IF NOT EXISTS content_scripts (
                    id              UUID PRIMARY KEY,
                    tenant_id       UUID NOT NULL,
                    product_id      UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
                    persona         VARCHAR(64) NOT NULL DEFAULT 'van_phong',
                    dialect         VARCHAR(32) NOT NULL DEFAULT 'neutral',
                    hook_text       TEXT NOT NULL,
                    body_text       TEXT NOT NULL,
                    cta_text        TEXT NOT NULL,
                    policy_warnings JSONB NOT NULL DEFAULT '[]'::jsonb,
                    provider        VARCHAR(32) NOT NULL DEFAULT 'template_vn',
                    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
                    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
                    created_by      UUID,
                    updated_by      UUID
                );

                CREATE INDEX IF NOT EXISTS idx_content_scripts_tenant_product
                    ON content_scripts (tenant_id, product_id, created_at DESC);
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS content_scripts;")
            .await?;
        Ok(())
    }
}
