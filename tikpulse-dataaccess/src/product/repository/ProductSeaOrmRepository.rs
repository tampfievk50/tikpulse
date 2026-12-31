use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbBackend, EntityTrait, FromQueryResult, QuerySelect,
    Statement,
};
use tikpulse_domain::dto::Product::Product;
use tikpulse_domain::dto::Shop::Shop;
use uuid::Uuid;

use crate::product::entity::{ProductEntity, ShopEntity};

#[derive(Debug, FromQueryResult)]
struct CategoryRow {
    category_path: Option<String>,
}

pub struct ProductSeaOrmRepository {
    db: DatabaseConnection,
}

impl ProductSeaOrmRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn upsert_shop(&self, shop: &Shop) -> Result<ShopEntity::Model, sea_orm::DbErr> {
        let stmt = Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"
            INSERT INTO shops (id, platform, region, external_id, name, rating, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, now(), now())
            ON CONFLICT (platform, region, external_id) DO UPDATE SET
                name = EXCLUDED.name,
                rating = COALESCE(EXCLUDED.rating, shops.rating),
                updated_at = now()
            RETURNING id, platform, region, external_id, name, rating, created_at, updated_at, created_by, updated_by
            "#,
            vec![
                shop.id.into(),
                shop.platform.clone().into(),
                shop.region.clone().into(),
                shop.external_id.clone().into(),
                shop.name.clone().into(),
                shop.rating.into(),
            ],
        );

        ShopEntity::Model::find_by_statement(stmt)
            .one(&self.db)
            .await?
            .ok_or_else(|| sea_orm::DbErr::Custom("upsert_shop returned no row".into()))
    }

    pub async fn find_shop_by_id(&self, id: Uuid) -> Result<Option<ShopEntity::Model>, sea_orm::DbErr> {
        ShopEntity::Entity::find_by_id(id).one(&self.db).await
    }

    pub async fn upsert_product(&self, product: &Product) -> Result<ProductEntity::Model, sea_orm::DbErr> {
        let stmt = Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"
            INSERT INTO products (
                id, shop_id, platform, region, external_id, title, category_path,
                image_url, product_url, status, first_seen_at, created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, now(), now(), now())
            ON CONFLICT (platform, region, external_id) DO UPDATE SET
                shop_id = COALESCE(EXCLUDED.shop_id, products.shop_id),
                title = EXCLUDED.title,
                category_path = COALESCE(EXCLUDED.category_path, products.category_path),
                image_url = COALESCE(EXCLUDED.image_url, products.image_url),
                product_url = COALESCE(EXCLUDED.product_url, products.product_url),
                updated_at = now()
            RETURNING id, shop_id, platform, region, external_id, title, category_path,
                      image_url, product_url, status, first_seen_at, created_at, updated_at, created_by, updated_by
            "#,
            vec![
                product.id.into(),
                product.shop_id.into(),
                product.platform.clone().into(),
                product.region.clone().into(),
                product.external_id.clone().into(),
                product.title.clone().into(),
                product.category_path.clone().into(),
                product.image_url.clone().into(),
                product.product_url.clone().into(),
                product.status.clone().into(),
            ],
        );

        ProductEntity::Model::find_by_statement(stmt)
            .one(&self.db)
            .await?
            .ok_or_else(|| sea_orm::DbErr::Custom("upsert_product returned no row".into()))
    }

    pub async fn find_product_by_id(&self, id: Uuid) -> Result<Option<ProductEntity::Model>, sea_orm::DbErr> {
        ProductEntity::Entity::find_by_id(id).one(&self.db).await
    }

    pub async fn list_all_product_ids(&self) -> Result<Vec<(Uuid, Option<Uuid>)>, sea_orm::DbErr> {
        ProductEntity::Entity::find()
            .select_only()
            .column(ProductEntity::Column::Id)
            .column(ProductEntity::Column::ShopId)
            .into_tuple::<(Uuid, Option<Uuid>)>()
            .all(&self.db)
            .await
    }

    pub async fn list_categories(&self) -> Result<Vec<String>, sea_orm::DbErr> {
        let rows = CategoryRow::find_by_statement(Statement::from_string(
            DbBackend::Postgres,
            "SELECT DISTINCT category_path FROM products WHERE category_path IS NOT NULL AND category_path <> '' ORDER BY category_path ASC",
        ))
        .all(&self.db)
        .await?;
        let _ = self.db.get_database_backend();
        Ok(rows.into_iter().filter_map(|r| r.category_path).collect())
    }
}
