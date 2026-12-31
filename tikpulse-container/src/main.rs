use dotenvy::dotenv;
use migration::MigratorTrait;
use tracing::{info, level_filters::LevelFilter};
use tracing_subscriber::EnvFilter;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use tikpulse_application::config::AppConfig::create_app_state;
use tikpulse_application::config::CorsConfig::CorsConfig;
use tikpulse_application::config::DatabaseConfig::DatabaseConfig;
use tikpulse_application::openapi::ApiDoc;
use tikpulse_application::rest::router::ApiRouter::create_router;
use tikpulse_application::worker::DailyScheduler::spawn_scheduler;

#[tokio::main]
async fn main() {
    dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::builder()
                .with_default_directive(LevelFilter::INFO.into())
                .from_env_lossy(),
        )
        .init();

    info!("Starting TikPulse VN Service v0.2.0...");

    let db = DatabaseConfig::connect()
        .await
        .expect("Failed to connect to PostgreSQL");

    info!("Running database migrations...");
    migration::Migrator::up(&db, None)
        .await
        .expect("Failed to run migrations");

    let state = create_app_state(db).await;

    // Optional daily scheduler for recomputing scores + dispatching alert rules
    spawn_scheduler(state.clone());

    let app = create_router(state)
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(CorsConfig::layer());

    let host = std::env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = std::env::var("PORT").unwrap_or_else(|_| "3010".to_string());
    let addr = format!("{}:{}", host, port);

    info!("TikPulse VN listening on http://{} (Swagger: /swagger-ui)", addr);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind TCP listener");
    axum::serve(listener, app).await.expect("Server failed");
}
