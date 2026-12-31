use std::sync::Arc;
use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::exception::GlobalExceptionHandler::AppError;
use crate::rest::response::ApiResponse::ApiResponse;
use crate::state::AppState::AppState;
use tikpulse_domain::dto::AlertRule::{
    AlertDispatchResult, AlertRule, CreateAlertRuleCommand, UpdateAlertRuleCommand,
};
use tikpulse_domain::dto::Claims::Claims;
use tikpulse_domain::r#enum::DomainError::DomainError;

#[utoipa::path(
    get,
    path = "/api/v1/alert-rules",
    tag = "Alerts",
    security(("bearerAuth" = [])),
    responses((status = 200, description = "List alert rules", body = ApiResponse<Vec<AlertRule>>))
)]
pub async fn list_rules(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<ApiResponse<Vec<AlertRule>>>, AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id".into())))?;
    let rules = state.alert_service.list_rules(tenant_id).await?;
    Ok(Json(ApiResponse::success(rules)))
}

#[utoipa::path(
    post,
    path = "/api/v1/alert-rules",
    tag = "Alerts",
    request_body = CreateAlertRuleCommand,
    security(("bearerAuth" = [])),
    responses((status = 201, description = "Create alert rule", body = ApiResponse<AlertRule>))
)]
pub async fn create_rule(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Json(cmd): Json<CreateAlertRuleCommand>,
) -> Result<(StatusCode, Json<ApiResponse<AlertRule>>), AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id".into())))?;
    let rule = state.alert_service.create_rule(tenant_id, claims.user_id(), cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::created(rule))))
}

#[utoipa::path(
    put,
    path = "/api/v1/alert-rules/{id}",
    tag = "Alerts",
    params(("id" = Uuid, Path, description = "Alert rule ID")),
    request_body = UpdateAlertRuleCommand,
    security(("bearerAuth" = [])),
    responses((status = 200, description = "Update alert rule", body = ApiResponse<AlertRule>))
)]
pub async fn update_rule(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<UpdateAlertRuleCommand>,
) -> Result<Json<ApiResponse<AlertRule>>, AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id".into())))?;
    let rule = state
        .alert_service
        .update_rule(tenant_id, id, claims.user_id(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(rule)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/alert-rules/{id}",
    tag = "Alerts",
    params(("id" = Uuid, Path, description = "Alert rule ID")),
    security(("bearerAuth" = [])),
    responses((status = 200, description = "Delete alert rule", body = ApiResponse<bool>))
)]
pub async fn delete_rule(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id".into())))?;
    let deleted = state.alert_service.delete_rule(tenant_id, id).await?;
    Ok(Json(ApiResponse::success(deleted)))
}

#[utoipa::path(
    post,
    path = "/api/v1/alert-rules/{id}/trigger",
    tag = "Alerts",
    params(("id" = Uuid, Path, description = "Alert rule ID")),
    security(("bearerAuth" = [])),
    responses((status = 200, description = "Evaluate and send alert now", body = ApiResponse<AlertDispatchResult>))
)]
pub async fn trigger_rule(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<AlertDispatchResult>>, AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id".into())))?;
    let result = state.alert_service.trigger_rule(tenant_id, id).await?;
    Ok(Json(ApiResponse::success(result)))
}
