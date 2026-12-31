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
use tikpulse_domain::dto::Claims::Claims;
use tikpulse_domain::dto::KanbanItem::{
    CreateKanbanItemCommand, KanbanItem, UpdateKanbanItemCommand,
};
use tikpulse_domain::r#enum::DomainError::DomainError;

#[utoipa::path(
    get,
    path = "/api/v1/kanban",
    tag = "Kanban",
    security(("bearerAuth" = [])),
    responses((status = 200, description = "List kanban pipeline items", body = ApiResponse<Vec<KanbanItem>>))
)]
pub async fn list_items(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<ApiResponse<Vec<KanbanItem>>>, AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id".into())))?;
    let items = state.kanban_service.list_items(tenant_id).await?;
    Ok(Json(ApiResponse::success(items)))
}

#[utoipa::path(
    post,
    path = "/api/v1/kanban",
    tag = "Kanban",
    request_body = CreateKanbanItemCommand,
    security(("bearerAuth" = [])),
    responses((status = 201, description = "Add product to Kanban pipeline", body = ApiResponse<KanbanItem>))
)]
pub async fn create_item(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Json(cmd): Json<CreateKanbanItemCommand>,
) -> Result<(StatusCode, Json<ApiResponse<KanbanItem>>), AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id".into())))?;
    let item = state
        .kanban_service
        .create_item(tenant_id, claims.user_id(), cmd)
        .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::created(item))))
}

#[utoipa::path(
    patch,
    path = "/api/v1/kanban/{id}",
    tag = "Kanban",
    params(("id" = Uuid, Path, description = "Kanban item ID")),
    request_body = UpdateKanbanItemCommand,
    security(("bearerAuth" = [])),
    responses((status = 200, description = "Update Kanban item stage/ROI", body = ApiResponse<KanbanItem>))
)]
pub async fn update_item(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<UpdateKanbanItemCommand>,
) -> Result<Json<ApiResponse<KanbanItem>>, AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id".into())))?;
    let item = state
        .kanban_service
        .update_item(tenant_id, id, claims.user_id(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(item)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/kanban/{id}",
    tag = "Kanban",
    params(("id" = Uuid, Path, description = "Kanban item ID")),
    security(("bearerAuth" = [])),
    responses((status = 200, description = "Remove Kanban item", body = ApiResponse<bool>))
)]
pub async fn delete_item(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let tenant_id = claims
        .tenant_uuid()
        .ok_or_else(|| AppError(DomainError::Unauthorized("Invalid tenant_id".into())))?;
    let deleted = state.kanban_service.delete_item(tenant_id, id).await?;
    Ok(Json(ApiResponse::success(deleted)))
}
