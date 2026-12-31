use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect,
};
use uuid::Uuid;

use crate::connector_job::entity::ConnectorJobEntity;

pub struct ConnectorJobSeaOrmRepository {
    db: DatabaseConnection,
}

impl ConnectorJobSeaOrmRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn insert(&self, model: ConnectorJobEntity::ActiveModel) -> Result<(), sea_orm::DbErr> {
        model.insert(&self.db).await?;
        Ok(())
    }

    pub async fn update(&self, model: ConnectorJobEntity::ActiveModel) -> Result<(), sea_orm::DbErr> {
        model.update(&self.db).await?;
        Ok(())
    }

    pub async fn list_by_tenant(
        &self,
        tenant_id: Uuid,
        limit: u64,
    ) -> Result<Vec<ConnectorJobEntity::Model>, sea_orm::DbErr> {
        ConnectorJobEntity::Entity::find()
            .filter(ConnectorJobEntity::Column::TenantId.eq(tenant_id))
            .order_by_desc(ConnectorJobEntity::Column::StartedAt)
            .limit(limit.clamp(1, 200))
            .all(&self.db)
            .await
    }
}
