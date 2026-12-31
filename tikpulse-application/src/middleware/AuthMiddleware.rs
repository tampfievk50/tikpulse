use axum::{
    extract::Request,
    http::header,
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, DecodingKey, Validation};

use crate::exception::GlobalExceptionHandler::AppError;
use tikpulse_domain::dto::Claims::Claims;
use tikpulse_domain::r#enum::DomainError::DomainError;

/// Verifies JWT tokens issued by `altsys/sso`.
/// When `DEV_BYPASS_AUTH=true` and no Authorization header is sent, falls back to
/// `DEV_DEFAULT_TENANT_ID` / `DEV_DEFAULT_USER_ID` for quick internal testing.
pub async fn require_auth(mut req: Request, next: Next) -> Result<Response, AppError> {
    let auth_header = req.headers().get(header::AUTHORIZATION);

    if let Some(value) = auth_header {
        let str_val = value.to_str().unwrap_or("");
        if !str_val.starts_with("Bearer ") {
            return Err(AppError(DomainError::Unauthorized(
                "Invalid authorization header format".into(),
            )));
        }
        let token = &str_val[7..];
        let secret = std::env::var("JWT_SECRET").map_err(|_| {
            AppError(DomainError::InternalError("JWT_SECRET is not configured".into()))
        })?;
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|e| AppError(DomainError::Unauthorized(format!("Invalid token: {}", e))))?;

        req.extensions_mut().insert(token_data.claims);
        return Ok(next.run(req).await);
    }

    let bypass = std::env::var("DEV_BYPASS_AUTH")
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    if bypass {
        let tenant_id = std::env::var("DEV_DEFAULT_TENANT_ID")
            .unwrap_or_else(|_| "00000000-0000-0000-0000-000000000001".to_string());
        let user_id = std::env::var("DEV_DEFAULT_USER_ID")
            .unwrap_or_else(|_| "00000000-0000-0000-0000-000000000001".to_string());

        req.extensions_mut().insert(Claims {
            sub: user_id,
            tenant_id,
            username: "internal-dev".to_string(),
            exp: usize::MAX,
            iat: 0,
            jti: "dev-bypass".to_string(),
        });
        return Ok(next.run(req).await);
    }

    Err(AppError(DomainError::Unauthorized(
        "Missing authorization header".into(),
    )))
}
