use async_trait::async_trait;
use chrono::{Datelike, NaiveDate, Utc};
use std::sync::Arc;
use uuid::Uuid;

use crate::dto::ProductScore::ProductScore;
use crate::dto::ProductSnapshot::ProductSnapshot;
use crate::port::input::ScorePort::ScorePort;
use crate::port::output::ProductRepositoryPort::ProductRepositoryPort;
use crate::port::output::ScoreRepositoryPort::ScoreRepositoryPort;
use crate::port::output::SnapshotRepositoryPort::SnapshotRepositoryPort;
use crate::r#enum::DomainError::DomainError;

pub struct ScoringService {
    product_repo: Arc<dyn ProductRepositoryPort>,
    snapshot_repo: Arc<dyn SnapshotRepositoryPort>,
    score_repo: Arc<dyn ScoreRepositoryPort>,
}

impl ScoringService {
    pub fn new(
        product_repo: Arc<dyn ProductRepositoryPort>,
        snapshot_repo: Arc<dyn SnapshotRepositoryPort>,
        score_repo: Arc<dyn ScoreRepositoryPort>,
    ) -> Self {
        Self {
            product_repo,
            snapshot_repo,
            score_repo,
        }
    }

    /// Detects Vietnam e-commerce double-digit Mega Sale days (1.1, 2.2, ..., 11.11, 12.12).
    pub fn is_mega_sale_day(date: NaiveDate) -> bool {
        date.month() == date.day()
    }

    /// Pure domain scoring function tuned for the Vietnam TikTok Shop Affiliate market.
    /// Opportunity Score is bounded to 0..100:
    /// - Velocity (30 pts): 7-day sales momentum
    /// - Margin (30 pts): Estimated VND commission per order (price * commission_pct)
    /// - Saturation (15 pts): Sales per active creator (rewards low-competition winners)
    /// - Price Fit (15 pts): VN impulse-buy sweet spot (99k - 499k VND)
    /// - Quality (10 pts): Shop rating (mitigates COD cancel/return risk)
    ///
    /// Also computes:
    /// - `acceleration`: ratio of 3-day daily run rate vs 7-day daily run rate (`(sold_3d/3) / (sold_7d/7)`)
    /// - `is_mega_sale_excluded`: whether double-digit Mega Sale snapshots were filtered out of baseline
    /// - `early_breakout` flag: strong acceleration + low creator count + low ad dependence
    pub fn compute_score(
        product_id: Uuid,
        score_date: NaiveDate,
        snapshots: &[ProductSnapshot],
        shop_rating: Option<f64>,
    ) -> Option<ProductScore> {
        let non_mega: Vec<&ProductSnapshot> = snapshots
            .iter()
            .filter(|s| !Self::is_mega_sale_day(s.snapshot_date))
            .collect();

        let is_mega_sale_excluded = non_mega.len() < snapshots.len();
        let active_snaps: Vec<&ProductSnapshot> = if !non_mega.is_empty() {
            non_mega
        } else {
            // Fall back to raw snapshots if every snapshot happened to land on a Mega Sale day
            snapshots.iter().collect()
        };

        let latest = *active_snaps.last()?;

        let sold_delta = |days: i64| -> i32 {
            let cutoff = score_date - chrono::Duration::days(days);
            let latest_sold = latest.total_sold.unwrap_or(0);
            let baseline = active_snaps
                .iter()
                .rev()
                .find(|s| s.snapshot_date <= cutoff)
                .or_else(|| active_snaps.first())
                .and_then(|s| s.total_sold)
                .unwrap_or(latest_sold);
            (latest_sold - baseline).max(0) as i32
        };

        let sold_3d = sold_delta(3);
        let sold_7d = if active_snaps.len() == 1 {
            // Cold-start fallback when only a single snapshot exists (e.g. first CSV import)
            (latest.total_sold.unwrap_or(0) / 4).max(0) as i32
        } else {
            sold_delta(7)
        };
        let sold_14d = sold_delta(14);

        let round2 = |v: f64| (v * 100.0).round() / 100.0;

        // Acceleration: compare recent 3-day daily rate against 7-day daily rate
        let acceleration = if active_snaps.len() >= 2 && sold_7d > 0 {
            let rate_3d = sold_3d as f64 / 3.0;
            let rate_7d = sold_7d as f64 / 7.0;
            round2((rate_3d / rate_7d).clamp(0.0, 5.0))
        } else {
            1.0
        };

        let comm_pct = latest.commission_pct.unwrap_or(0.0).clamp(0.0, 1.0);
        let net_comm_vnd = (latest.price_vnd as f64 * comm_pct).round() as i64;

        let margin_score = (net_comm_vnd as f64 / 60_000.0).min(1.0) * 30.0;

        let price_fit_score = if (99_000..=499_000).contains(&latest.price_vnd) {
            15.0
        } else if (50_000..=800_000).contains(&latest.price_vnd) {
            8.0
        } else {
            3.0
        };

        let velocity_score = (sold_7d as f64 / 500.0).min(1.0) * 30.0;

        let saturation_score = match latest.active_creators {
            Some(c) if c > 0 => ((sold_7d as f64 / c as f64) / 20.0).min(1.0) * 15.0,
            _ => 7.5,
        };

        let quality_score = match shop_rating {
            Some(r) => ((r - 4.0) / 1.0).clamp(0.0, 1.0) * 10.0,
            None => 5.0,
        };

        let opportunity_score = round2(
            (velocity_score + margin_score + saturation_score + price_fit_score + quality_score)
                .clamp(0.0, 100.0),
        );

        let low_creators = latest.active_creators.map(|c| c <= 25).unwrap_or(true);
        let organic_friendly = latest.ad_share_pct.map(|a| a < 0.50).unwrap_or(true);

        let mut flags = Vec::new();
        if acceleration >= 1.35 && sold_7d >= 50 && low_creators && organic_friendly {
            flags.push("early_breakout".to_string());
        }
        if sold_7d >= 300 {
            flags.push("rising_fast".to_string());
        }
        if let Some(c) = latest.active_creators {
            if c > 0 && c <= 25 && sold_7d >= 100 {
                flags.push("low_competition".to_string());
            }
        }
        if comm_pct >= 0.15 {
            flags.push("high_commission".to_string());
        }
        if let Some(ad_share) = latest.ad_share_pct {
            if ad_share >= 0.70 {
                flags.push("ad_heavy".to_string());
            }
        }
        if let Some(stock) = latest.stock {
            if stock < 100 {
                flags.push("low_stock".to_string());
            }
        }
        if let Some(r) = shop_rating {
            if r < 4.3 {
                flags.push("quality_risk".to_string());
            }
        }
        if is_mega_sale_excluded {
            flags.push("mega_sale_filtered".to_string());
        }

        Some(ProductScore {
            product_id,
            score_date,
            sold_3d,
            sold_7d,
            sold_14d,
            acceleration,
            is_mega_sale_excluded,
            velocity_score: round2(velocity_score),
            margin_score: round2(margin_score),
            saturation_score: round2(saturation_score),
            price_fit_score: round2(price_fit_score),
            quality_score: round2(quality_score),
            opportunity_score,
            net_comm_vnd,
            flags,
            computed_at: Utc::now(),
        })
    }
}

#[async_trait]
impl ScorePort for ScoringService {
    async fn recompute_scores(&self, score_date: NaiveDate) -> Result<usize, DomainError> {
        let products = self.product_repo.list_all_product_ids().await?;
        let mut computed = 0usize;

        for (product_id, shop_id) in products {
            let snapshots = self
                .snapshot_repo
                .list_recent_for_scoring(product_id, score_date, 21)
                .await?;
            if snapshots.is_empty() {
                continue;
            }

            let shop_rating = match shop_id {
                Some(sid) => self
                    .product_repo
                    .find_shop_by_id(sid)
                    .await?
                    .and_then(|s| s.rating),
                None => None,
            };

            if let Some(score) =
                ScoringService::compute_score(product_id, score_date, &snapshots, shop_rating)
            {
                self.score_repo.upsert_score(&score).await?;
                computed += 1;
            }
        }

        Ok(computed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(date: &str, price: i64, comm: f64, sold: i64, creators: i32) -> ProductSnapshot {
        ProductSnapshot {
            product_id: Uuid::nil(),
            snapshot_date: NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap(),
            source: "csv_import".into(),
            price_vnd: price,
            commission_pct: Some(comm),
            total_sold: Some(sold),
            gmv_vnd_est: Some(price * sold),
            active_creators: Some(creators),
            video_count: Some(20),
            live_count: Some(3),
            ad_share_pct: Some(0.2),
            stock: Some(500),
            recorded_at: Utc::now(),
        }
    }

    #[test]
    fn scores_low_competition_vn_winner_high() {
        let snaps = vec![
            snap("2026-12-16", 250_000, 0.20, 1000, 10),
            snap("2026-12-20", 250_000, 0.20, 1100, 12),
            snap("2026-12-23", 250_000, 0.20, 1450, 15),
        ];
        let date = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        let score = ScoringService::compute_score(Uuid::nil(), date, &snaps, Some(4.9)).unwrap();

        assert_eq!(score.sold_3d, 350);
        assert_eq!(score.sold_7d, 450);
        assert_eq!(score.net_comm_vnd, 50_000);
        assert!(score.acceleration > 1.5, "accel was {}", score.acceleration);
        assert!(score.opportunity_score >= 85.0, "score was {}", score.opportunity_score);
        assert!(score.flags.contains(&"early_breakout".to_string()));
        assert!(score.flags.contains(&"rising_fast".to_string()));
        assert!(score.flags.contains(&"low_competition".to_string()));
        assert!(score.flags.contains(&"high_commission".to_string()));
    }

    #[test]
    fn excludes_double_digit_mega_sale_day() {
        let snaps = vec![
            snap("2026-12-10", 200_000, 0.15, 500, 10),
            snap("2026-12-12", 200_000, 0.15, 1800, 12), // 12.12 Mega Sale spike
            snap("2026-12-15", 200_000, 0.15, 700, 12),
        ];
        let date = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        let score = ScoringService::compute_score(Uuid::nil(), date, &snaps, Some(4.7)).unwrap();

        assert!(score.is_mega_sale_excluded);
        assert_eq!(score.sold_7d, 200);
        assert!(score.flags.contains(&"mega_sale_filtered".to_string()));
    }

    #[test]
    fn flags_low_stock_and_quality_risk() {
        let mut s = snap("2026-12-23", 1_200_000, 0.05, 80, 50);
        s.stock = Some(20);
        s.ad_share_pct = Some(0.85);
        let date = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        let score = ScoringService::compute_score(Uuid::nil(), date, &[s], Some(4.0)).unwrap();

        assert!(score.flags.contains(&"low_stock".to_string()));
        assert!(score.flags.contains(&"ad_heavy".to_string()));
        assert!(score.flags.contains(&"quality_risk".to_string()));
    }
}
