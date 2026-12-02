//! Kratos session validation middleware.

use axum::{
  extract::{Request, State},
  http::StatusCode,
  middleware::Next,
  response::Response,
};
use us_service_kit::kratos::KratosClient;

use crate::{config::Config, models::user::User};

/// Session middleware that validates Kratos session and extracts user.
pub async fn session_middleware(
  State(config): State<Config>,
  mut request: Request,
  next: Next,
) -> Result<Response, StatusCode> {
  // Extract session cookie
  let cookie_header = request
    .headers()
    .get("cookie")
    .and_then(|h| h.to_str().ok())
    .ok_or(StatusCode::UNAUTHORIZED)?;

  // Create Kratos client
  let kratos = KratosClient::new(config.kratos.public_url.clone())
    .with_admin_url(config.kratos.admin_url.clone());

  // Validate session with Kratos
  let session = kratos
    .whoami_cookie(cookie_header)
    .await
    .map_err(|e| match e {
      us_service_kit::Error::Auth(_) => StatusCode::UNAUTHORIZED,
      _ => {
        tracing::error!("Kratos unavailable: {}", e);
        StatusCode::SERVICE_UNAVAILABLE
      }
    })?;

  // Extract user from identity
  let user = User::from_identity(&session.identity).map_err(|e| {
    tracing::error!("Invalid Kratos identity: {}", e);
    StatusCode::INTERNAL_SERVER_ERROR
  })?;

  // Store user in request extensions
  request.extensions_mut().insert(user);

  Ok(next.run(request).await)
}
