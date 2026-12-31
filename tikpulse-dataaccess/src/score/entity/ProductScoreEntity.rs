use chrono::{DateTime, NaiveDate, Utc};
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "product_scores")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub product_id: Uuid,
    #[sea_orm(primary_key, auto_increment = false)]
    pub score_date: NaiveDate,
    pub sold_3d: i32,
    pub sold_7d: i32,
    pub sold_14d: i32,
    pub acceleration: f64,
    pub is_mega_sale_excluded: bool,
    pub velocity_score: f64,
    pub margin_score: f64,
    pub saturation_score: f64,
    pub price_fit_score: f64,
    pub quality_score: f64,
    pub opportunity_score: f64,
    pub net_comm_vnd: i64,
    pub flags_json: Json,
    pub computed_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
