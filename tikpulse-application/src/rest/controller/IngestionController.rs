use std::sync::Arc;
use axum::{
    extract::{Extension, Multipart, Path, State},
    http::StatusCode,
    Json,
};

use crate::exception::GlobalExceptionHandler::AppError;
use crate::rest::response::ApiResponse::ApiResponse;
use crate::state::AppState::AppState;
use tikpulse_domain::dto::Claims::Claims;
use tikpulse_domain::dto::ConnectorJob::ConnectorJob;
use tikpulse_domain::r#enum::DataSource::DataSource;
use tikpulse_domain::r#enum::DomainError::DomainError;
use tikpulse_integration::connector::CsvImportConnector::CsvImportConnector;
use tikpulse_integration::connector::DataConnectorPort::DataConnectorPort;
use tikpulse_integration::connector::KalodataApiConnector::KalodataApiConnector;
use tikpulse_integration::connector::TiktokAffiliateConnector::TiktokAffiliateConnector;

#[utoipa::path(
    post,
    path = "/api/v1/ingestion/import-csv",
    tag = "Ingestion",
    security(("bearerAuth" = [])),
    responses((status = 201, description = "CSV imported and scored", body = ApiResponse<ConnectorJob>))
)]
pub async fn import_csv(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<ApiResponse<ConnectorJob>>), AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id in token".into())))?;
    let user_id = claims.user_id();

    let mut file_bytes: Option<Vec<u8>> = None;
    let mut source = DataSource::CsvImport;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError(DomainError::ValidationError(format!("Multipart error: {}", e))))?
    {
        match field.name() {
            Some("file") => {
                let data = field
                    .bytes()
                    .await
                    .map_err(|e| AppError(DomainError::ValidationError(format!("Failed reading file: {}", e))))?;
                file_bytes = Some(data.to_vec());
            }
            Some("source") => {
                if let Ok(val) = field.text().await {
                    source = DataSource::from_str_lossy(&val);
                }
            }
            _ => {}
        }
    }

    let bytes = file_bytes
        .ok_or_else(|| AppError(DomainError::ValidationError("Missing multipart field 'file'".into())))?;

    let parsed = CsvImportConnector::parse_bytes(&bytes);
    if parsed.records.is_empty() && !parsed.errors.is_empty() {
        return Err(AppError(DomainError::ValidationError(
            parsed.errors.into_iter().take(5).collect::<Vec<_>>().join(" | "),
        )));
    }

    let job = state
        .ingestion_service
        .ingest_records(tenant_id, user_id, source, parsed.records, parsed.errors)
        .await?;

    Ok((StatusCode::CREATED, Json(ApiResponse::created(job))))
}

#[utoipa::path(
    post,
    path = "/api/v1/ingestion/sync/{source}",
    tag = "Ingestion",
    params(("source" = String, Path, description = "tiktok_affiliate_api | kalodata_api")),
    security(("bearerAuth" = [])),
    responses((status = 201, description = "Synced from external authorized API", body = ApiResponse<ConnectorJob>))
)]
pub async fn sync_source(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(source): Path<String>,
) -> Result<(StatusCode, Json<ApiResponse<ConnectorJob>>), AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id in token".into())))?;

    let connector: Box<dyn DataConnectorPort> = match source.trim().to_lowercase().as_str() {
        "tiktok_affiliate_api" | "tiktok" => Box::new(TiktokAffiliateConnector::new()),
        "kalodata_api" | "kalodata" => Box::new(KalodataApiConnector::new()),
        other => {
            return Err(AppError(DomainError::ValidationError(format!(
                "Unsupported sync source '{}'. Use tiktok_affiliate_api or kalodata_api",
                other
            ))));
        }
    };

    let records = connector.fetch_records().await?;
    let job = state
        .ingestion_service
        .ingest_records(tenant_id, claims.user_id(), connector.source(), records, Vec::new())
        .await?;

    Ok((StatusCode::CREATED, Json(ApiResponse::created(job))))
}

#[utoipa::path(
    get,
    path = "/api/v1/ingestion/jobs",
    tag = "Ingestion",
    security(("bearerAuth" = [])),
    responses((status = 200, description = "Ingestion jobs history", body = ApiResponse<Vec<ConnectorJob>>))
)]
pub async fn list_jobs(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<ApiResponse<Vec<ConnectorJob>>>, AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id in token".into())))?;
    let jobs = state.ingestion_service.list_jobs(tenant_id, 50).await?;
    Ok(Json(ApiResponse::success(jobs)))
}
