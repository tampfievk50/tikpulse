use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

use crate::rest::response::ApiResponse::ApiResponse;

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthStatus {
    pub status: String,
    pub service: String,
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "System",
    responses((status = 200, description = "Service is healthy", body = ApiResponse<HealthStatus>))
)]
pub async fn health_check() -> Json<ApiResponse<HealthStatus>> {
    Json(ApiResponse::success(HealthStatus {
        status: "ok".to_string(),
        service: "tikpulse".to_string(),
    }))
}
