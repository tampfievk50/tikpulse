use std::sync::Arc;
use sea_orm::DatabaseConnection;

use crate::state::AppState::AppState;

use tikpulse_dataaccess::alert_rule::adapter::AlertRuleRepositoryImpl::AlertRuleRepositoryImpl;
use tikpulse_dataaccess::alert_rule::repository::AlertRuleSeaOrmRepository::AlertRuleSeaOrmRepository;
use tikpulse_dataaccess::connector_job::adapter::ConnectorJobRepositoryImpl::ConnectorJobRepositoryImpl;
use tikpulse_dataaccess::connector_job::repository::ConnectorJobSeaOrmRepository::ConnectorJobSeaOrmRepository;
use tikpulse_dataaccess::content_script::adapter::ContentScriptRepositoryImpl::ContentScriptRepositoryImpl;
use tikpulse_dataaccess::content_script::repository::ContentScriptSeaOrmRepository::ContentScriptSeaOrmRepository;
use tikpulse_dataaccess::kanban::adapter::KanbanRepositoryImpl::KanbanRepositoryImpl;
use tikpulse_dataaccess::kanban::repository::KanbanSeaOrmRepository::KanbanSeaOrmRepository;
use tikpulse_dataaccess::product::adapter::ProductRepositoryImpl::ProductRepositoryImpl;
use tikpulse_dataaccess::product::repository::ProductSeaOrmRepository::ProductSeaOrmRepository;
use tikpulse_dataaccess::score::adapter::ScoreRepositoryImpl::ScoreRepositoryImpl;
use tikpulse_dataaccess::score::repository::ScoreSeaOrmRepository::ScoreSeaOrmRepository;
use tikpulse_dataaccess::snapshot::adapter::SnapshotRepositoryImpl::SnapshotRepositoryImpl;
use tikpulse_dataaccess::snapshot::repository::SnapshotSeaOrmRepository::SnapshotSeaOrmRepository;

use tikpulse_domain::port::input::AlertPort::AlertPort;
use tikpulse_domain::port::input::IngestionPort::IngestionPort;
use tikpulse_domain::port::input::KanbanPort::KanbanPort;
use tikpulse_domain::port::input::ProductPort::ProductPort;
use tikpulse_domain::port::input::ScorePort::ScorePort;
use tikpulse_domain::port::input::ScriptPort::ScriptPort;

use tikpulse_domain::service::AlertService::AlertService;
use tikpulse_domain::service::IngestionService::IngestionService;
use tikpulse_domain::service::KanbanService::KanbanService;
use tikpulse_domain::service::ProductService::ProductService;
use tikpulse_domain::service::ScoringService::ScoringService;
use tikpulse_domain::service::ScriptService::ScriptService;

use tikpulse_integration::ai::LlmScriptClient::LlmScriptClient;
use tikpulse_integration::notifier::WebhookNotifier::WebhookNotifier;

pub async fn create_app_state(db: DatabaseConnection) -> Arc<AppState> {
    let product_repo = Arc::new(ProductRepositoryImpl::new(ProductSeaOrmRepository::new(db.clone())));
    let snapshot_repo = Arc::new(SnapshotRepositoryImpl::new(SnapshotSeaOrmRepository::new(db.clone())));
    let score_repo = Arc::new(ScoreRepositoryImpl::new(ScoreSeaOrmRepository::new(db.clone())));
    let job_repo = Arc::new(ConnectorJobRepositoryImpl::new(ConnectorJobSeaOrmRepository::new(db.clone())));
    let alert_repo = Arc::new(AlertRuleRepositoryImpl::new(AlertRuleSeaOrmRepository::new(db.clone())));
    let script_repo = Arc::new(ContentScriptRepositoryImpl::new(ContentScriptSeaOrmRepository::new(db.clone())));
    let kanban_repo = Arc::new(KanbanRepositoryImpl::new(KanbanSeaOrmRepository::new(db)));

    let notifier = Arc::new(WebhookNotifier::new());
    let llm_client = Arc::new(LlmScriptClient::new());

    let product_service = Arc::new(ProductService::new(
        product_repo.clone(),
        snapshot_repo.clone(),
        score_repo.clone(),
    )) as Arc<dyn ProductPort>;

    let score_service = Arc::new(ScoringService::new(
        product_repo.clone(),
        snapshot_repo.clone(),
        score_repo.clone(),
    )) as Arc<dyn ScorePort>;

    let ingestion_service = Arc::new(IngestionService::new(
        product_repo.clone(),
        snapshot_repo.clone(),
        job_repo,
        score_service.clone(),
    )) as Arc<dyn IngestionPort>;

    let alert_service = Arc::new(AlertService::new(
        alert_repo,
        score_repo,
        notifier,
    )) as Arc<dyn AlertPort>;

    let script_service = Arc::new(ScriptService::new(
        product_repo.clone(),
        snapshot_repo,
        script_repo,
        llm_client,
    )) as Arc<dyn ScriptPort>;

    let kanban_service = Arc::new(KanbanService::new(
        kanban_repo,
        product_repo,
    )) as Arc<dyn KanbanPort>;

    Arc::new(AppState {
        product_service,
        score_service,
        ingestion_service,
        alert_service,
        script_service,
        kanban_service,
    })
}
