//! Service configuration.

use serde::Deserialize;

/// Service configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
  /// Server configuration.
  pub server: ServerConfig,

  /// Database configuration.
  pub database: DatabaseConfig,

  /// NATS configuration.
  pub nats: NatsConfig,

  /// Kratos configuration.
  pub kratos: KratosConfig,
}

/// Server configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
  /// gRPC port.
  #[serde(default = "default_port")]
  pub port: u16,
}

/// Database configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
  /// Database URL.
  pub url: String,

  /// Max connections.
  #[serde(default = "default_max_connections")]
  pub max_connections: u32,
}

/// NATS configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct NatsConfig {
  /// NATS server URL.
  pub url: String,
}

/// Kratos configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct KratosConfig {
  /// Kratos public URL (used to validate session tokens).
  pub public_url: String,
}

fn default_port() -> u16 {
  50051
}

fn default_max_connections() -> u32 {
  10
}

impl Config {
  /// Load configuration from environment.
  pub fn load() -> anyhow::Result<Self> {
    let env = std::env::var("ENV").unwrap_or_else(|_| "dev".to_string());

    let config = us_service_kit::config::load_config(
      "config",
      &env, 
      "SYNC",
    )?;

    Ok(config)
  }
}