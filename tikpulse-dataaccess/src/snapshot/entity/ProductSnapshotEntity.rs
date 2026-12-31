use chrono::{DateTime, NaiveDate, Utc};
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "product_snapshots")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub product_id: Uuid,
    #[sea_orm(primary_key, auto_increment = false)]
    pub snapshot_date: NaiveDate,
    #[sea_orm(primary_key, auto_increment = false)]
    pub source: String,
    pub price_vnd: i64,
    pub commission_pct: Option<f64>,
    pub total_sold: Option<i64>,
    pub gmv_vnd_est: Option<i64>,
    pub active_creators: Option<i32>,
    pub video_count: Option<i32>,
    pub live_count: Option<i32>,
    pub ad_share_pct: Option<f64>,
    pub stock: Option<i32>,
    pub recorded_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
