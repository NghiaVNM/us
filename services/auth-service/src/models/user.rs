//! User identity model.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use us_service_kit::kratos::Identity;

use crate::error::{Error, Result};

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
  pub fn from_identity(identity: &Identity) -> Result<Self> {
    let id = Uuid::parse_str(&identity.id)
      .map_err(|e| Error::Internal(format!("Kratos identity ID is not a UUID: {}", e)))?;

    let email = identity
      .traits
      .get("email")
      .and_then(|v| v.as_str())
      .unwrap_or("unknown@example.com")
      .to_string();

    Ok(Self {
      id,
      email,
      traits: identity.traits.clone(), 
    })
  }
}