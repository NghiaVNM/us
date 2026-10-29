//! Kratos API client.

use reqwest::Client;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{Error, Result};

/// Kratos client.
#[derive(Clone)]
pub struct KratosClient {
  client: Client,
  public_url: String,
  admin_url: String
}

/// Kratos session response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
  pub id: String,
  pub active: bool,
  pub identity: Identity,
}

/// Kratos identity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identity {
  pub id: String,
  pub traits: serde_json::Value,
}

impl KratosClient {
  /// Create a new Kratos client.
  pub fn new(public_url: String, admin_url: String) -> Self {
    Self {
      client: Client::new(),
      public_url,
      admin_url,
    }
  }

  /// Validate session using whoami endpoint.
  pub async fn whoami(&self, cookie: &str) -> Result<Session> {
    let url = format!("{}/sessions/whoami", self.public_url);

    let response = self
      .client
      .get(&url)
      .header("Cookie", cookie)
      .send()
      .await
      .map_err(|e| Error::Kratos(format!("Failed to call Kratos: {}", e)))?;

    if !response.status().is_success() {
      return Err(Error::Unauthorized(format!(
        "Invalid session: {}",
        response.status()
      )));
    }

    let session = response
      .json::<Session>()
      .await
      .map_err(|e| Error::Kratos(format!("Failed to parse session: {}", e)))?;

    if !session.active {
      return Err(Error::Unauthorized("Session is not active".to_string()));
    }

    Ok(session)
  }

  /// Get identity by ID.
  pub async fn get_identity(&self, identity_id: &str) -> Result<Identity> {
    let url = format!("{}/admin/identities/{}", self.admin_url, identity_id);

    let response = self
      .client
      .get(&url)
      .send()
      .await
      .map_err(|e| Error::Kratos(format!("Failed to call Kratos admin: {}", e)))?;

    if !response.status().is_success() {
      return Err(Error::Internal(format!(
        "Failed to get identity: {}",
        response.status()
      )));
    }

    let identity = response
      .json::<Identity>()
      .await
      .map_err(|e| Error::Kratos(format!("Failed to parse identity: {}", e)))?;

    Ok(identity)
  }
}