use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            r#"
            CREATE TABLE IF NOT EXISTS shops (
                id          UUID PRIMARY KEY,
                platform    VARCHAR(40) NOT NULL,
                region      VARCHAR(10) NOT NULL DEFAULT 'VN',
                external_id VARCHAR(120) NOT NULL,
                name        VARCHAR(255) NOT NULL,
                rating      DOUBLE PRECISION,
                created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
                updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
                created_by  UUID,
                updated_by  UUID,
                UNIQUE (platform, region, external_id)
            );

            CREATE TABLE IF NOT EXISTS products (
                id            UUID PRIMARY KEY,
                shop_id       UUID REFERENCES shops(id) ON DELETE SET NULL,
                platform      VARCHAR(40) NOT NULL,
                region        VARCHAR(10) NOT NULL DEFAULT 'VN',
                external_id   VARCHAR(120) NOT NULL,
                title         VARCHAR(512) NOT NULL,
                category_path VARCHAR(255),
                image_url     TEXT,
                product_url   TEXT,
                status        VARCHAR(32) NOT NULL DEFAULT 'active',
                first_seen_at TIMESTAMPTZ NOT NULL DEFAULT now(),
                created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
                updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
                created_by    UUID,
                updated_by    UUID,
                UNIQUE (platform, region, external_id)
            );

            CREATE INDEX IF NOT EXISTS idx_products_category ON products (category_path);
            CREATE INDEX IF NOT EXISTS idx_products_region_platform ON products (region, platform);
            CREATE INDEX IF NOT EXISTS idx_products_shop_id ON products (shop_id);
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS products; DROP TABLE IF EXISTS shops;")
            .await?;
        Ok(())
    }
}
