use chrono::{DateTime, Utc};
use sea_orm::{
    ActiveModelTrait, DatabaseConnection, DbBackend, FromQueryResult, Statement, EntityTrait,
    ModelTrait, QueryFilter, ColumnTrait,
};
use tikpulse_domain::dto::KanbanItem::KanbanItem;
use uuid::Uuid;

use crate::kanban::entity::KanbanItemEntity;

#[derive(Debug, FromQueryResult)]
struct KanbanJoinRow {
    id: Uuid,
    tenant_id: Uuid,
    product_id: Uuid,
    product_title: Option<String>,
    stage: String,
    assignee_name: Option<String>,
    notes: Option<String>,
    actual_gmv_vnd: i64,
    actual_comm_vnd: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

pub struct KanbanSeaOrmRepository {
    db: DatabaseConnection,
}

impl KanbanSeaOrmRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn insert(&self, model: KanbanItemEntity::ActiveModel) -> Result<(), sea_orm::DbErr> {
        model.insert(&self.db).await?;
        Ok(())
    }

    pub async fn update(&self, model: KanbanItemEntity::ActiveModel) -> Result<(), sea_orm::DbErr> {
        model.update(&self.db).await?;
        Ok(())
    }

    pub async fn find_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<KanbanItem>, sea_orm::DbErr> {
        let stmt = Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"
            SELECT k.id, k.tenant_id, k.product_id, p.title AS product_title,
                   k.stage, k.assignee_name, k.notes, k.actual_gmv_vnd, k.actual_comm_vnd,
                   k.created_at, k.updated_at
            FROM kanban_items k
            LEFT JOIN products p ON p.id = k.product_id
            WHERE k.tenant_id = $1 AND k.id = $2
            "#,
            vec![tenant_id.into(), id.into()],
        );
        Ok(KanbanJoinRow::find_by_statement(stmt).one(&self.db).await?.map(row_to_domain))
    }

    pub async fn list_by_tenant(&self, tenant_id: Uuid) -> Result<Vec<KanbanItem>, sea_orm::DbErr> {
        let stmt = Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"
            SELECT k.id, k.tenant_id, k.product_id, p.title AS product_title,
                   k.stage, k.assignee_name, k.notes, k.actual_gmv_vnd, k.actual_comm_vnd,
                   k.created_at, k.updated_at
            FROM kanban_items k
            LEFT JOIN products p ON p.id = k.product_id
            WHERE k.tenant_id = $1
            ORDER BY k.updated_at DESC
            "#,
            vec![tenant_id.into()],
        );
        Ok(KanbanJoinRow::find_by_statement(stmt)
            .all(&self.db)
            .await?
            .into_iter()
            .map(row_to_domain)
            .collect())
    }

    pub async fn delete_by_id(&self, tenant_id: Uuid, id: Uuid) -> Result<bool, sea_orm::DbErr> {
        match KanbanItemEntity::Entity::find_by_id(id)
            .filter(KanbanItemEntity::Column::TenantId.eq(tenant_id))
            .one(&self.db)
            .await?
        {
            Some(m) => {
                m.delete(&self.db).await?;
                Ok(true)
            }
            None => Ok(false),
        }
    }
}

fn row_to_domain(r: KanbanJoinRow) -> KanbanItem {
    KanbanItem {
        id: r.id,
        tenant_id: r.tenant_id,
        product_id: r.product_id,
        product_title: r.product_title,
        stage: r.stage,
        assignee_name: r.assignee_name,
        notes: r.notes,
        actual_gmv_vnd: r.actual_gmv_vnd,
        actual_comm_vnd: r.actual_comm_vnd,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}
