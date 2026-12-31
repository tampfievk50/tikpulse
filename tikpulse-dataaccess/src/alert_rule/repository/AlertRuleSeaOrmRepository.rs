use chrono::{DateTime, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, ModelTrait, QueryFilter,
    QueryOrder, Set,
};
use uuid::Uuid;

use crate::alert_rule::entity::AlertRuleEntity;

pub struct AlertRuleSeaOrmRepository {
    db: DatabaseConnection,
}

impl AlertRuleSeaOrmRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn insert(&self, model: AlertRuleEntity::ActiveModel) -> Result<(), sea_orm::DbErr> {
        model.insert(&self.db).await?;
        Ok(())
    }

    pub async fn update(&self, model: AlertRuleEntity::ActiveModel) -> Result<(), sea_orm::DbErr> {
        model.update(&self.db).await?;
        Ok(())
    }

    pub async fn find_by_id(
        &self,
        tenant_id: Uuid,
        id: Uuid,
    ) -> Result<Option<AlertRuleEntity::Model>, sea_orm::DbErr> {
        AlertRuleEntity::Entity::find_by_id(id)
            .filter(AlertRuleEntity::Column::TenantId.eq(tenant_id))
            .one(&self.db)
            .await
    }

    pub async fn list_by_tenant(
        &self,
        tenant_id: Uuid,
    ) -> Result<Vec<AlertRuleEntity::Model>, sea_orm::DbErr> {
        AlertRuleEntity::Entity::find()
            .filter(AlertRuleEntity::Column::TenantId.eq(tenant_id))
            .order_by_desc(AlertRuleEntity::Column::CreatedAt)
            .all(&self.db)
            .await
    }

    pub async fn list_all_active(&self) -> Result<Vec<AlertRuleEntity::Model>, sea_orm::DbErr> {
        AlertRuleEntity::Entity::find()
            .filter(AlertRuleEntity::Column::IsActive.eq(true))
            .all(&self.db)
            .await
    }

    pub async fn mark_triggered(
        &self,
        id: Uuid,
        triggered_at: DateTime<Utc>,
    ) -> Result<(), sea_orm::DbErr> {
        if let Some(model) = AlertRuleEntity::Entity::find_by_id(id).one(&self.db).await? {
            let mut active: AlertRuleEntity::ActiveModel = model.into();
            active.last_triggered_at = Set(Some(triggered_at));
            active.updated_at = Set(triggered_at);
            active.update(&self.db).await?;
        }
        Ok(())
    }

    pub async fn delete_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<bool, sea_orm::DbErr> {
        match self.find_by_id(tenant_id, id).await? {
            Some(m) => {
                m.delete(&self.db).await?;
                Ok(true)
            }
            None => Ok(false),
        }
    }
}
