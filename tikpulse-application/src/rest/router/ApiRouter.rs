use std::sync::Arc;
use axum::{
    middleware,
    routing::{get, patch, post, put},
    Router,
};

use crate::middleware::AuthMiddleware::require_auth;
use crate::rest::controller::{
    AlertController, HealthController, IngestionController, KanbanController, ProductController,
    ScriptController,
};
use crate::state::AppState::AppState;

pub fn create_router(state: Arc<AppState>) -> Router {
    let api_routes = Router::new()
        // Products & Scoring
        .route("/products", get(ProductController::list_products))
        .route("/products/{id}", get(ProductController::get_product_detail))
        .route("/categories", get(ProductController::list_categories))
        .route("/scores/recompute", post(ProductController::recompute_scores))
        // Ingestion (CSV + Official API Sync)
        .route("/ingestion/import-csv", post(IngestionController::import_csv))
        .route("/ingestion/sync/{source}", post(IngestionController::sync_source))
        .route("/ingestion/jobs", get(IngestionController::list_jobs))
        // Alerts (Telegram / Lark / Webhook)
        .route("/alert-rules", get(AlertController::list_rules).post(AlertController::create_rule))
        .route("/alert-rules/{id}", put(AlertController::update_rule).delete(AlertController::delete_rule))
        .route("/alert-rules/{id}/trigger", post(AlertController::trigger_rule))
        // AI Content Lab & VN Policy Guard
        .route("/scripts", get(ScriptController::list_scripts))
        .route("/scripts/generate", post(ScriptController::generate_script))
        .route("/scripts/policy-check", post(ScriptController::policy_check))
        // Kanban Pipeline & ROI
        .route("/kanban", get(KanbanController::list_items).post(KanbanController::create_item))
        .route("/kanban/{id}", patch(KanbanController::update_item).delete(KanbanController::delete_item))
        .layer(middleware::from_fn(require_auth));

    Router::new()
        .route("/health", get(HealthController::health_check))
        .nest("/api/v1", api_routes)
        .with_state(state)
}
