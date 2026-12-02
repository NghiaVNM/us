//! Shared Kratos API client for session validation.
//!
//! Used by any servcie that needs to authenticate requests against
//! any Ory Kratos identity server: cookie-based for browser clients,
//! session-token-based for native/gRPC clients.

use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// Kratos API client.
#[derive(Clone)]
pub struct KratosClient {
  client: Client,
  public_url: String,
  admin_url: Option<String>,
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
  /// Create a new Kratos client for the public API.
  pub fn new(public_url: impl Into<String>) -> Self {
    Self {
      client: Client::new(),
      public_url: public_url.into(),
      admin_url: None,
    }
  }

  /// Attach an admin API URL, required only for admin operations
  /// like `get_identity`.
  pub fn with_admin_url(mut self, admin_url: impl Into<String>) -> Self {
    self.admin_url = Some(admin_url.into());
    self
  }

  /// Validate a browser session using a `Cookie` header.
  pub async fn whoami_cookie(&self, cookie: &str) -> Result<Session> {
    let request = self
      .client
      .get(format!("{}/sessions/whoami", self.public_url))
      .header("Cookie", cookie);

    self.send_whoami(request).await
  }

  /// Validate a native/API session using a session token.
  ///
  /// Used by non-browser clients (gRPC, mobile, CLI) that authenticate
  /// with `X-Session-Token` instead of a cookie.
  pub async fn whoami_token(&self, token: &str) -> Result<Session> {
    let request = self
      .client
      .get(format!("{}/sessions/whoami", self.public_url))
      .header("X-Session-Token", token);

    self.send_whoami(request).await
  }

  async fn send_whoami(&self, request: reqwest::RequestBuilder) -> Result<Session> {
    let response = request
      .send()
      .await
      .map_err(|e| Error::http(format!("Failed to call Kratos: {}", e)))?;

    let status = response.status();
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
      return Err(Error::auth(format!("Invalid session: {}", status)));
    }
    if !status.is_success() {
      return Err(Error::http(format!("Kratos returned {}", status)));
    }

    let session = response
      .json::<Session>()
      .await
      .map_err(|e| Error::http(format!("Failed to parse session: {}", e)))?;

    if !session.active {
      return Err(Error::auth("Session is not active"));
    }

    Ok(session)
  }

  /// Get identity by ID via the admin API.
  pub async fn get_identity(&self, identity_id: &str) -> Result<Identity> {
    let admin_url = self
      .admin_url
      .as_ref()
      .ok_or_else(|| Error::config("Kratos admin URL not configured"))?;

    let response = self
      .client
      .get(format!("{}/admin/identities/{}", admin_url, identity_id))
      .send()
      .await
      .map_err(|e| Error::http(format!("Failed to call Kratos admin: {}", e)))?;

    if !response.status().is_success() {
      return Err(Error::internal(format!(
        "Failed to get identity: {}",
        response.status()
      )));
    }

    response
      .json::<Identity>()
      .await
      .map_err(|e| Error::http(format!("Failed to parse identity: {}", e)))
  }
}
