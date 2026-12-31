use tikpulse_domain::dto::ProductSnapshot::ProductSnapshot;

use crate::snapshot::entity::ProductSnapshotEntity;

pub struct SnapshotDataMapper;

impl SnapshotDataMapper {
    pub fn to_domain(m: &ProductSnapshotEntity::Model) -> ProductSnapshot {
        ProductSnapshot {
            product_id: m.product_id,
            snapshot_date: m.snapshot_date,
            source: m.source.clone(),
            price_vnd: m.price_vnd,
            commission_pct: m.commission_pct,
            total_sold: m.total_sold,
            gmv_vnd_est: m.gmv_vnd_est,
            active_creators: m.active_creators,
            video_count: m.video_count,
            live_count: m.live_count,
            ad_share_pct: m.ad_share_pct,
            stock: m.stock,
            recorded_at: m.recorded_at,
        }
    }
}
