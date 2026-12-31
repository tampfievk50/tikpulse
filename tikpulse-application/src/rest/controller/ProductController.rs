use std::sync::Arc;
use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::Utc;
use uuid::Uuid;

use crate::exception::GlobalExceptionHandler::AppError;
use crate::rest::payload::ProductPayload::{
    ListProductsQuery, RecomputeScoresRequest, RecomputeScoresResponse,
};
use crate::rest::response::ApiResponse::ApiResponse;
use crate::state::AppState::AppState;
use tikpulse_domain::dto::ProductDetail::ProductDetail;
use tikpulse_domain::dto::ProductSummary::ProductPage;

#[utoipa::path(
    get,
    path = "/api/v1/products",
    tag = "Products",
    params(ListProductsQuery),
    security(("bearerAuth" = [])),
    responses((status = 200, description = "Ranked products", body = ApiResponse<ProductPage>))
)]
pub async fn list_products(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListProductsQuery>,
) -> Result<Json<ApiResponse<ProductPage>>, AppError> {
    let page = state.product_service.list_products(query.into()).await?;
    Ok(Json(ApiResponse::success(page)))
}

#[utoipa::path(
    get,
    path = "/api/v1/products/{id}",
    tag = "Products",
    params(("id" = Uuid, Path, description = "Product ID")),
    security(("bearerAuth" = [])),
    responses((status = 200, description = "Product detail with score & snapshots", body = ApiResponse<ProductDetail>))
)]
pub async fn get_product_detail(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ProductDetail>>, AppError> {
    let detail = state.product_service.get_product_detail(id).await?;
    Ok(Json(ApiResponse::success(detail)))
}

#[utoipa::path(
    get,
    path = "/api/v1/categories",
    tag = "Products",
    security(("bearerAuth" = [])),
    responses((status = 200, description = "Available categories", body = ApiResponse<Vec<String>>))
)]
pub async fn list_categories(
    State(state): State<Arc<AppState>>,
) -> Result<Json<ApiResponse<Vec<String>>>, AppError> {
    let categories = state.product_service.list_categories().await?;
    Ok(Json(ApiResponse::success(categories)))
}

#[utoipa::path(
    post,
    path = "/api/v1/scores/recompute",
    tag = "Products",
    request_body = RecomputeScoresRequest,
    security(("bearerAuth" = [])),
    responses((status = 200, description = "Scores recomputed", body = ApiResponse<RecomputeScoresResponse>))
)]
pub async fn recompute_scores(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RecomputeScoresRequest>,
) -> Result<Json<ApiResponse<RecomputeScoresResponse>>, AppError> {
    let score_date = req.score_date.unwrap_or_else(|| Utc::now().date_naive());
    let products_scored = state.score_service.recompute_scores(score_date).await?;
    Ok(Json(ApiResponse::success(RecomputeScoresResponse {
        score_date,
        products_scored,
    })))
}
