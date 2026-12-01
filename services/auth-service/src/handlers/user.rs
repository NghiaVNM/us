//! User handlers.

use axum::{extract::Extension, Json};
use serde_json::{json, Value};

use crate::{error::Result, models::user::User};

/// Get current user.
///
/// Extracts authenticated user from session middleware.
pub async fn get_current_user(Extension(user): Extension<User>) -> Result<Json<Value>> {
  Ok(Json(json!({
    "user": {
      "id": user.id.to_string(),
      "email": user.email,
      "traits": user.traits,
    }
  })))
}
