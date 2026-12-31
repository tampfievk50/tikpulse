use chrono::Utc;
use sea_orm::Set;
use tikpulse_domain::dto::ConnectorJob::ConnectorJob;
use uuid::Uuid;

use crate::connector_job::entity::ConnectorJobEntity;

pub struct ConnectorJobDataMapper;

impl ConnectorJobDataMapper {
    pub fn to_domain(m: &ConnectorJobEntity::Model) -> ConnectorJob {
        ConnectorJob {
            id: m.id,
            tenant_id: m.tenant_id,
            source: m.source.clone(),
            status: m.status.clone(),
            rows_total: m.rows_total,
            rows_ingested: m.rows_ingested,
            rows_failed: m.rows_failed,
            error_summary: m.error_summary.clone(),
            started_at: m.started_at,
            finished_at: m.finished_at,
        }
    }

    pub fn to_active_model(job: &ConnectorJob, actor_id: Option<Uuid>, is_insert: bool) -> ConnectorJobEntity::ActiveModel {
        let now = Utc::now();
        ConnectorJobEntity::ActiveModel {
            id: Set(job.id),
            tenant_id: Set(job.tenant_id),
            source: Set(job.source.clone()),
            status: Set(job.status.clone()),
            rows_total: Set(job.rows_total),
            rows_ingested: Set(job.rows_ingested),
            rows_failed: Set(job.rows_failed),
            error_summary: Set(job.error_summary.clone()),
            started_at: Set(job.started_at),
            finished_at: Set(job.finished_at),
            created_at: Set(if is_insert { now } else { job.started_at }),
            updated_at: Set(now),
            created_by: if is_insert { Set(actor_id) } else { sea_orm::NotSet },
            updated_by: Set(actor_id),
        }
    }
}
