//! User identity model.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use us_service_kit::kratos::Identity;

/// User identity from Kratos.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
  /// User ID.
  pub id: Uuid,

  /// Email address.
  pub email: String,

  /// User traits (additional metadata).
  #[serde(default)]
  pub traits: serde_json::Value,
}

impl User {
  /// Create User from Kratos Identity.
  pub fn from_identity(identity: &Identity) -> Self {
    let id = Uuid::parse_str(&identity.id).unwrap_or_else(|_| Uuid::nil());

    let email = identity
      .traits
      .get("email")
      .and_then(|v| v.as_str())
      .unwrap_or("unknown@example.com")
      .to_string();

    Self {
      id,
      email,
      traits: identity.traits.clone(), 
    }
  }
}