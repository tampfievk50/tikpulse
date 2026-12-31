use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::rest::controller::{
    AlertController, HealthController, IngestionController, KanbanController, ProductController,
    ScriptController,
};
use crate::rest::payload::ProductPayload::{RecomputeScoresRequest, RecomputeScoresResponse};
use crate::rest::response::ApiResponse::ApiResponse;
use tikpulse_domain::dto::AlertRule::{
    AlertDispatchResult, AlertRule, CreateAlertRuleCommand, UpdateAlertRuleCommand,
};
use tikpulse_domain::dto::ConnectorJob::ConnectorJob;
use tikpulse_domain::dto::ContentScript::{
    ContentScript, GenerateScriptCommand, PolicyCheckResult, PolicyWarning,
};
use tikpulse_domain::dto::KanbanItem::{
    CreateKanbanItemCommand, KanbanItem, UpdateKanbanItemCommand,
};
use tikpulse_domain::dto::Product::Product;
use tikpulse_domain::dto::ProductDetail::ProductDetail;
use tikpulse_domain::dto::ProductFilter::ProductFilter;
use tikpulse_domain::dto::ProductScore::ProductScore;
use tikpulse_domain::dto::ProductSnapshot::ProductSnapshot;
use tikpulse_domain::dto::ProductSummary::{ProductPage, ProductSummary};
use tikpulse_domain::dto::Shop::Shop;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "TikPulse VN API",
        version = "0.2.0",
        description = "Vietnam Social Commerce Intelligence — Radar, Alerts, Official API Sync, AI Content Lab, Policy Guard & Kanban"
    ),
    paths(
        HealthController::health_check,
        ProductController::list_products,
        ProductController::get_product_detail,
        ProductController::list_categories,
        ProductController::recompute_scores,
        IngestionController::import_csv,
        IngestionController::sync_source,
        IngestionController::list_jobs,
        AlertController::list_rules,
        AlertController::create_rule,
        AlertController::update_rule,
        AlertController::delete_rule,
        AlertController::trigger_rule,
        ScriptController::generate_script,
        ScriptController::list_scripts,
        ScriptController::policy_check,
        KanbanController::list_items,
        KanbanController::create_item,
        KanbanController::update_item,
        KanbanController::delete_item,
    ),
    components(
        schemas(
            HealthController::HealthStatus,
            ApiResponse<HealthController::HealthStatus>,
            ApiResponse<ProductPage>,
            ApiResponse<ProductDetail>,
            ApiResponse<Vec<String>>,
            ApiResponse<RecomputeScoresResponse>,
            ApiResponse<ConnectorJob>,
            ApiResponse<Vec<ConnectorJob>>,
            ApiResponse<AlertRule>,
            ApiResponse<Vec<AlertRule>>,
            ApiResponse<AlertDispatchResult>,
            ApiResponse<ContentScript>,
            ApiResponse<Vec<ContentScript>>,
            ApiResponse<PolicyCheckResult>,
            ApiResponse<KanbanItem>,
            ApiResponse<Vec<KanbanItem>>,
            ApiResponse<bool>,
            ProductPage,
            ProductSummary,
            ProductDetail,
            ProductFilter,
            Product,
            Shop,
            ProductScore,
            ProductSnapshot,
            RecomputeScoresRequest,
            RecomputeScoresResponse,
            ConnectorJob,
            AlertRule,
            CreateAlertRuleCommand,
            UpdateAlertRuleCommand,
            AlertDispatchResult,
            ContentScript,
            PolicyWarning,
            GenerateScriptCommand,
            PolicyCheckResult,
            ScriptController::PolicyCheckRequest,
            KanbanItem,
            CreateKanbanItemCommand,
            UpdateKanbanItemCommand,
        )
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "System", description = "Health & diagnostics"),
        (name = "Products", description = "VN Winning Product Radar & Scoring APIs"),
        (name = "Ingestion", description = "CSV Import & Official API Sync"),
        (name = "Alerts", description = "Telegram / Lark / Webhook Alert Rules"),
        (name = "Content Lab", description = "AI Vietnamese Script Generator & Policy Guard"),
        (name = "Kanban", description = "Product -> Script -> Post -> ROI Pipeline"),
    )
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearerAuth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
    }
}
