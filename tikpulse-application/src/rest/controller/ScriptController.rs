use std::sync::Arc;
use axum::{
    extract::{Extension, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::exception::GlobalExceptionHandler::AppError;
use crate::rest::response::ApiResponse::ApiResponse;
use crate::state::AppState::AppState;
use tikpulse_domain::dto::Claims::Claims;
use tikpulse_domain::dto::ContentScript::{
    ContentScript, GenerateScriptCommand, PolicyCheckResult,
};
use tikpulse_domain::r#enum::DomainError::DomainError;

#[derive(Debug, Deserialize, IntoParams)]
pub struct ListScriptsQuery {
    pub product_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PolicyCheckRequest {
    pub text: String,
}

#[utoipa::path(
    post,
    path = "/api/v1/scripts/generate",
    tag = "Content Lab",
    request_body = GenerateScriptCommand,
    security(("bearerAuth" = [])),
    responses((status = 201, description = "Generated Vietnamese script with policy warnings", body = ApiResponse<ContentScript>))
)]
pub async fn generate_script(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Json(cmd): Json<GenerateScriptCommand>,
) -> Result<(StatusCode, Json<ApiResponse<ContentScript>>), AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id".into())))?;
    let script = state
        .script_service
        .generate_script(tenant_id, claims.user_id(), cmd)
        .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::created(script))))
}

#[utoipa::path(
    get,
    path = "/api/v1/scripts",
    tag = "Content Lab",
    params(ListScriptsQuery),
    security(("bearerAuth" = [])),
    responses((status = 200, description = "List generated scripts", body = ApiResponse<Vec<ContentScript>>))
)]
pub async fn list_scripts(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<ListScriptsQuery>,
) -> Result<Json<ApiResponse<Vec<ContentScript>>>, AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id".into())))?;
    let scripts = state.script_service.list_scripts(tenant_id, q.product_id).await?;
    Ok(Json(ApiResponse::success(scripts)))
}

#[utoipa::path(
    post,
    path = "/api/v1/scripts/policy-check",
    tag = "Content Lab",
    request_body = PolicyCheckRequest,
    security(("bearerAuth" = [])),
    responses((status = 200, description = "Vietnamese TikTok Shop policy scan result", body = ApiResponse<PolicyCheckResult>))
)]
pub async fn policy_check(
    State(state): State<Arc<AppState>>,
    Json(req): Json<PolicyCheckRequest>,
) -> Json<ApiResponse<PolicyCheckResult>> {
    Json(ApiResponse::success(state.script_service.check_policy(&req.text)))
}
