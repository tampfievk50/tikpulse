use tikpulse_domain::dto::ProductScore::ProductScore;

use crate::score::entity::ProductScoreEntity;

pub struct ScoreDataMapper;

impl ScoreDataMapper {
    pub fn to_domain(m: &ProductScoreEntity::Model) -> ProductScore {
        let flags = serde_json::from_value::<Vec<String>>(m.flags_json.clone()).unwrap_or_default();
        ProductScore {
            product_id: m.product_id,
            score_date: m.score_date,
            sold_3d: m.sold_3d,
            sold_7d: m.sold_7d,
            sold_14d: m.sold_14d,
            acceleration: m.acceleration,
            is_mega_sale_excluded: m.is_mega_sale_excluded,
            velocity_score: m.velocity_score,
            margin_score: m.margin_score,
            saturation_score: m.saturation_score,
            price_fit_score: m.price_fit_score,
            quality_score: m.quality_score,
            opportunity_score: m.opportunity_score,
            net_comm_vnd: m.net_comm_vnd,
            flags,
            computed_at: m.computed_at,
        }
    }
}
