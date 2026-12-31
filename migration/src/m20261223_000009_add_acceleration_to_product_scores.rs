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
                ALTER TABLE product_scores
                    ADD COLUMN IF NOT EXISTS acceleration DOUBLE PRECISION NOT NULL DEFAULT 1.0,
                    ADD COLUMN IF NOT EXISTS is_mega_sale_excluded BOOLEAN NOT NULL DEFAULT FALSE;
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                ALTER TABLE product_scores
                    DROP COLUMN IF EXISTS acceleration,
                    DROP COLUMN IF EXISTS is_mega_sale_excluded;
                "#,
            )
            .await?;
        Ok(())
    }
}
