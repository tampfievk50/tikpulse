use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use uuid::Uuid;

use crate::content_script::entity::ContentScriptEntity;

pub struct ContentScriptSeaOrmRepository {
    db: DatabaseConnection,
}

impl ContentScriptSeaOrmRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn insert(&self, model: ContentScriptEntity::ActiveModel) -> Result<(), sea_orm::DbErr> {
        model.insert(&self.db).await?;
        Ok(())
    }

    pub async fn list_by_tenant(
        &self,
        tenant_id: Uuid,
        product_id: Option<Uuid>,
    ) -> Result<Vec<ContentScriptEntity::Model>, sea_orm::DbErr> {
        let mut query = ContentScriptEntity::Entity::find()
            .filter(ContentScriptEntity::Column::TenantId.eq(tenant_id));
        if let Some(pid) = product_id {
            query = query.filter(ContentScriptEntity::Column::ProductId.eq(pid));
        }
        query
            .order_by_desc(ContentScriptEntity::Column::CreatedAt)
            .all(&self.db)
            .await
    }
}
