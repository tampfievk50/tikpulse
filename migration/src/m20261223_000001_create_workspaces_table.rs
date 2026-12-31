use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            r#"
            CREATE TABLE IF NOT EXISTS workspaces (
                id            UUID PRIMARY KEY,
                tenant_id     UUID NOT NULL UNIQUE,
                name          VARCHAR(255) NOT NULL,
                plan_code     VARCHAR(50) NOT NULL DEFAULT 'internal',
                settings_json JSONB NOT NULL DEFAULT '{}'::jsonb,
                is_active     BOOLEAN NOT NULL DEFAULT TRUE,
                created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
                updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
                created_by    UUID,
                updated_by    UUID
            );
            "#,
        )
        .await?;

        // Seed default internal workspace
        db.execute_unprepared(
            r#"
            INSERT INTO workspaces (id, tenant_id, name, plan_code)
            VALUES (
                '00000000-0000-0000-0000-000000000001',
                '00000000-0000-0000-0000-000000000001',
                'Internal VN Workspace',
                'internal'
            )
            ON CONFLICT (tenant_id) DO NOTHING;
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS workspaces;")
            .await?;
        Ok(())
    }
}
