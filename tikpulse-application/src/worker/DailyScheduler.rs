use std::sync::Arc;
use std::time::Duration;
use chrono::Utc;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::state::AppState::AppState;
use tikpulse_integration::connector::DataConnectorPort::DataConnectorPort;
use tikpulse_integration::connector::KalodataApiConnector::KalodataApiConnector;
use tikpulse_integration::connector::TiktokAffiliateConnector::TiktokAffiliateConnector;

/// Background Tokio scheduler that runs on interval:
/// 1. Auto-syncs configured external official APIs (when `SCHEDULER_AUTO_SYNC=true`, default true):
///    - TikTok Shop Partner API (VN) if `TIKTOK_APP_KEY` + `TIKTOK_APP_SECRET` + `TIKTOK_ACCESS_TOKEN` are set
///    - Kalodata REST API if `KALODATA_API_KEY` is set
/// 2. Recomputes `product_scores` (including `acceleration`, Mega Sale exclusion, `early_breakout`)
/// 3. Evaluates and dispatches all active `alert_rules` (Telegram / Lark / Webhook)
///
/// Controlled via `.env`:
/// - `ENABLE_SCHEDULER=true`
/// - `SCHEDULER_AUTO_SYNC=true`
/// - `SCHEDULER_INTERVAL_MINUTES=1440` (default daily)
pub fn spawn_scheduler(state: Arc<AppState>) {
    let enabled = std::env::var("ENABLE_SCHEDULER")
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    if !enabled {
        info!("DailyScheduler disabled (set ENABLE_SCHEDULER=true to enable)");
        return;
    }

    let auto_sync = std::env::var("SCHEDULER_AUTO_SYNC")
        .map(|v| !v.eq_ignore_ascii_case("false"))
        .unwrap_or(true);

    let interval_mins = std::env::var("SCHEDULER_INTERVAL_MINUTES")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(1440)
        .max(1);

    let tenant_id = std::env::var("DEV_DEFAULT_TENANT_ID")
        .ok()
        .and_then(|v| Uuid::parse_str(&v).ok())
        .unwrap_or_else(|| Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap());

    info!(interval_mins, auto_sync, "Starting TikPulse DailyScheduler");

    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(interval_mins * 60));
        ticker.tick().await; // skip immediate first tick on boot
        loop {
            ticker.tick().await;

            // Step 1: Auto-sync configured official API connectors
            if auto_sync {
                run_configured_connectors(&state, tenant_id).await;
            }

            // Step 2: Recompute VN Opportunity Score + acceleration + Mega Sale filtering
            let today = Utc::now().date_naive();
            match state.score_service.recompute_scores(today).await {
                Ok(n) => info!(products_scored = n, "Scheduler recomputed scores"),
                Err(e) => error!(error = %e, "Scheduler score recompute failed"),
            }

            // Step 3: Evaluate & send active alert rules
            match state.alert_service.run_all_active_rules().await {
                Ok(results) => {
                    let sent = results.iter().filter(|r| r.sent).count();
                    info!(total = results.len(), sent, "Scheduler evaluated alert rules");
                }
                Err(e) => error!(error = %e, "Scheduler alert evaluation failed"),
            }
        }
    });
}

fn has_env(key: &str) -> bool {
    std::env::var(key).map(|v| !v.trim().is_empty()).unwrap_or(false)
}

async fn run_configured_connectors(state: &Arc<AppState>, tenant_id: Uuid) {
    let mut connectors: Vec<Box<dyn DataConnectorPort>> = Vec::new();

    if has_env("TIKTOK_APP_KEY") && has_env("TIKTOK_APP_SECRET") && has_env("TIKTOK_ACCESS_TOKEN") {
        connectors.push(Box::new(TiktokAffiliateConnector::new()));
    }
    if has_env("KALODATA_API_KEY") {
        connectors.push(Box::new(KalodataApiConnector::new()));
    }

    if connectors.is_empty() {
        info!("DailyScheduler auto-sync: no external API keys configured, skipping sync");
        return;
    }

    for connector in connectors {
        let source = connector.source();
        match connector.fetch_records().await {
            Ok(records) => {
                let count = records.len();
                match state
                    .ingestion_service
                    .ingest_records(tenant_id, None, source.clone(), records, Vec::new())
                    .await
                {
                    Ok(job) => info!(
                        source = source.as_str(),
                        fetched = count,
                        ingested = job.rows_ingested,
                        "Scheduler auto-sync completed"
                    ),
                    Err(e) => error!(source = source.as_str(), error = %e, "Scheduler ingest failed"),
                }
            }
            Err(e) => warn!(source = source.as_str(), error = %e, "Scheduler connector fetch failed"),
        }
    }
}
