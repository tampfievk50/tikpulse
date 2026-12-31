use chrono::NaiveDate;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, EntityTrait, FromQueryResult,
    QueryFilter, QueryOrder, Statement, Value,
};
use tikpulse_domain::dto::ProductFilter::ProductFilter;
use tikpulse_domain::dto::ProductScore::ProductScore;
use tikpulse_domain::dto::ProductSummary::{ProductPage, ProductSummary};
use uuid::Uuid;

use crate::score::entity::ProductScoreEntity;

#[derive(Debug, FromQueryResult)]
struct CountRow {
    total: i64,
}

#[derive(Debug, FromQueryResult)]
struct RankedProductRow {
    id: Uuid,
    external_id: String,
    title: String,
    category_path: Option<String>,
    image_url: Option<String>,
    product_url: Option<String>,
    platform: String,
    region: String,
    shop_name: Option<String>,
    shop_rating: Option<f64>,
    snapshot_date: Option<NaiveDate>,
    price_vnd: Option<i64>,
    commission_pct: Option<f64>,
    net_comm_vnd: i64,
    total_sold: Option<i64>,
    sold_7d: i32,
    acceleration: f64,
    is_mega_sale_excluded: bool,
    gmv_vnd_est: Option<i64>,
    active_creators: Option<i32>,
    stock: Option<i32>,
    opportunity_score: f64,
    velocity_score: f64,
    margin_score: f64,
    saturation_score: f64,
    flags_json: serde_json::Value,
}

pub struct ScoreSeaOrmRepository {
    db: DatabaseConnection,
}

impl ScoreSeaOrmRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn upsert(&self, s: &ProductScore) -> Result<(), sea_orm::DbErr> {
        let flags_json = serde_json::to_value(&s.flags).unwrap_or_else(|_| serde_json::json!([]));
        let stmt = Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"
            INSERT INTO product_scores (
                product_id, score_date, sold_3d, sold_7d, sold_14d, acceleration, is_mega_sale_excluded,
                velocity_score, margin_score, saturation_score, price_fit_score, quality_score,
                opportunity_score, net_comm_vnd, flags_json, computed_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, now())
            ON CONFLICT (product_id, score_date) DO UPDATE SET
                sold_3d = EXCLUDED.sold_3d,
                sold_7d = EXCLUDED.sold_7d,
                sold_14d = EXCLUDED.sold_14d,
                acceleration = EXCLUDED.acceleration,
                is_mega_sale_excluded = EXCLUDED.is_mega_sale_excluded,
                velocity_score = EXCLUDED.velocity_score,
                margin_score = EXCLUDED.margin_score,
                saturation_score = EXCLUDED.saturation_score,
                price_fit_score = EXCLUDED.price_fit_score,
                quality_score = EXCLUDED.quality_score,
                opportunity_score = EXCLUDED.opportunity_score,
                net_comm_vnd = EXCLUDED.net_comm_vnd,
                flags_json = EXCLUDED.flags_json,
                computed_at = now()
            "#,
            vec![
                s.product_id.into(),
                s.score_date.into(),
                s.sold_3d.into(),
                s.sold_7d.into(),
                s.sold_14d.into(),
                s.acceleration.into(),
                s.is_mega_sale_excluded.into(),
                s.velocity_score.into(),
                s.margin_score.into(),
                s.saturation_score.into(),
                s.price_fit_score.into(),
                s.quality_score.into(),
                s.opportunity_score.into(),
                s.net_comm_vnd.into(),
                flags_json.into(),
            ],
        );

        self.db.execute(stmt).await?;
        Ok(())
    }

    pub async fn find_latest_by_product(
        &self,
        product_id: Uuid,
    ) -> Result<Option<ProductScoreEntity::Model>, sea_orm::DbErr> {
        ProductScoreEntity::Entity::find()
            .filter(ProductScoreEntity::Column::ProductId.eq(product_id))
            .order_by_desc(ProductScoreEntity::Column::ScoreDate)
            .one(&self.db)
            .await
    }

    pub async fn query_ranked_products(
        &self,
        filter: &ProductFilter,
    ) -> Result<ProductPage, sea_orm::DbErr> {
        let page = filter.page.unwrap_or(1).max(1);
        let page_size = filter.page_size.unwrap_or(20).clamp(1, 100);
        let offset = (page - 1) * page_size;

        let mut conditions: Vec<String> = Vec::new();
        let mut values: Vec<Value> = Vec::new();

        let push_val = |vals: &mut Vec<Value>, v: Value| -> usize {
            vals.push(v);
            vals.len()
        };

        if let Some(q) = filter.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let idx = push_val(&mut values, format!("%{}%", q).into());
            conditions.push(format!("(p.title ILIKE ${} OR p.external_id ILIKE ${} OR COALESCE(sh.name, '') ILIKE ${})", idx, idx, idx));
        }
        if let Some(cat) = filter.category.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let idx = push_val(&mut values, cat.to_string().into());
            conditions.push(format!("p.category_path = ${}", idx));
        }
        if let Some(min_p) = filter.min_price_vnd {
            let idx = push_val(&mut values, min_p.into());
            conditions.push(format!("COALESCE(sn.price_vnd, 0) >= ${}", idx));
        }
        if let Some(max_p) = filter.max_price_vnd {
            let idx = push_val(&mut values, max_p.into());
            conditions.push(format!("COALESCE(sn.price_vnd, 0) <= ${}", idx));
        }
        if let Some(min_c) = filter.min_commission_pct {
            let idx = push_val(&mut values, min_c.into());
            conditions.push(format!("COALESCE(sn.commission_pct, 0) >= ${}", idx));
        }
        if let Some(min_s) = filter.min_score {
            let idx = push_val(&mut values, min_s.into());
            conditions.push(format!("COALESCE(sc.opportunity_score, 0) >= ${}", idx));
        }
        if let Some(max_cr) = filter.max_creators {
            let idx = push_val(&mut values, max_cr.into());
            conditions.push(format!("COALESCE(sn.active_creators, 0) <= ${}", idx));
        }

        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };

        let order_clause = match filter.sort_by.as_deref() {
            Some("acceleration") => "COALESCE(sc.acceleration, 1.0) DESC, COALESCE(sc.opportunity_score, 0) DESC",
            Some("sold_7d") => "COALESCE(sc.sold_7d, 0) DESC, COALESCE(sc.opportunity_score, 0) DESC",
            Some("commission") => "COALESCE(sn.commission_pct, 0) DESC, COALESCE(sc.opportunity_score, 0) DESC",
            Some("net_comm") => "COALESCE(sc.net_comm_vnd, 0) DESC, COALESCE(sc.opportunity_score, 0) DESC",
            Some("gmv") => "COALESCE(sn.gmv_vnd_est, 0) DESC",
            Some("price_asc") => "COALESCE(sn.price_vnd, 0) ASC",
            Some("price_desc") => "COALESCE(sn.price_vnd, 0) DESC",
            _ => "COALESCE(sc.opportunity_score, 0) DESC, COALESCE(sc.sold_7d, 0) DESC",
        };

        let base_from = r#"
            FROM products p
            LEFT JOIN shops sh ON sh.id = p.shop_id
            LEFT JOIN LATERAL (
                SELECT * FROM product_snapshots s
                WHERE s.product_id = p.id
                ORDER BY s.snapshot_date DESC, s.recorded_at DESC
                LIMIT 1
            ) sn ON TRUE
            LEFT JOIN LATERAL (
                SELECT * FROM product_scores ps
                WHERE ps.product_id = p.id
                ORDER BY ps.score_date DESC
                LIMIT 1
            ) sc ON TRUE
        "#;

        let count_sql = format!("SELECT COUNT(*)::bigint AS total {} {}", base_from, where_clause);
        let count_stmt = Statement::from_sql_and_values(DbBackend::Postgres, count_sql, values.clone());
        let total = CountRow::find_by_statement(count_stmt)
            .one(&self.db)
            .await?
            .map(|r| r.total.max(0) as u64)
            .unwrap_or(0);

        let limit_idx = push_val(&mut values, (page_size as i64).into());
        let offset_idx = push_val(&mut values, (offset as i64).into());

        let data_sql = format!(
            r#"
            SELECT
                p.id,
                p.external_id,
                p.title,
                p.category_path,
                p.image_url,
                p.product_url,
                p.platform,
                p.region,
                sh.name AS shop_name,
                sh.rating AS shop_rating,
                sn.snapshot_date,
                sn.price_vnd,
                sn.commission_pct,
                COALESCE(sc.net_comm_vnd, 0)::bigint AS net_comm_vnd,
                sn.total_sold,
                COALESCE(sc.sold_7d, 0)::int AS sold_7d,
                COALESCE(sc.acceleration, 1.0)::double precision AS acceleration,
                COALESCE(sc.is_mega_sale_excluded, FALSE) AS is_mega_sale_excluded,
                sn.gmv_vnd_est,
                sn.active_creators,
                sn.stock,
                COALESCE(sc.opportunity_score, 0)::double precision AS opportunity_score,
                COALESCE(sc.velocity_score, 0)::double precision AS velocity_score,
                COALESCE(sc.margin_score, 0)::double precision AS margin_score,
                COALESCE(sc.saturation_score, 0)::double precision AS saturation_score,
                COALESCE(sc.flags_json, '[]'::jsonb) AS flags_json
            {} {}
            ORDER BY {}
            LIMIT ${} OFFSET ${}
            "#,
            base_from, where_clause, order_clause, limit_idx, offset_idx
        );

        let data_stmt = Statement::from_sql_and_values(DbBackend::Postgres, data_sql, values);
        let rows = RankedProductRow::find_by_statement(data_stmt)
            .all(&self.db)
            .await?;

        let items = rows
            .into_iter()
            .map(|r| ProductSummary {
                id: r.id,
                external_id: r.external_id,
                title: r.title,
                category_path: r.category_path,
                image_url: r.image_url,
                product_url: r.product_url,
                platform: r.platform,
                region: r.region,
                shop_name: r.shop_name,
                shop_rating: r.shop_rating,
                snapshot_date: r.snapshot_date,
                price_vnd: r.price_vnd,
                commission_pct: r.commission_pct,
                net_comm_vnd: r.net_comm_vnd,
                total_sold: r.total_sold,
                sold_7d: r.sold_7d,
                acceleration: r.acceleration,
                is_mega_sale_excluded: r.is_mega_sale_excluded,
                gmv_vnd_est: r.gmv_vnd_est,
                active_creators: r.active_creators,
                stock: r.stock,
                opportunity_score: r.opportunity_score,
                velocity_score: r.velocity_score,
                margin_score: r.margin_score,
                saturation_score: r.saturation_score,
                flags: serde_json::from_value::<Vec<String>>(r.flags_json).unwrap_or_default(),
            })
            .collect();

        Ok(ProductPage {
            items,
            total,
            page,
            page_size,
        })
    }
}
