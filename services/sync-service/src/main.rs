//! Sync service - gRPC server for event synchronization.

mod config;
mod convert;
mod error;
mod handlers;
mod service;

use std::net::SocketAddr;
use tonic::transport::Server;
use us_protocol::sync::v1_tonic::sync_service_server::SyncServiceServer;
use us_service_kit::kratos::KratosClient;
use us_sync::EventPublisher;

use crate::{config::Config, service::SyncServiceImpl};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
  // Initialize tracking
  us_service_kit::tracing::init_tracing();

  // Load configuration
  let config = Config::load()?;
  tracing::info!("Loaded configuration: {:?}", config);

  // Connect to database
  let pool = sqlx::postgres::PgPoolOptions::new()
    .max_connections(config.database.max_connections)
    .connect(&config.database.url)
    .await?;
  tracing::info!("Connected to database");

  // Apply pending migrations (safe with several instances: sqlx takes an advisory lock).
  us_sync::MIGRATOR.run(&pool).await?;
  tracing::info!("Database migrations up to date");

  // Connect to NATS
  let publisher = EventPublisher::connect(&config.nats.url).await?;
  tracing::info!("Connected to NATS at {}", config.nats.url);

  // Kratos client for session authentication
  let kratos = KratosClient::new(config.kratos.public_url.clone());

  // Create service
  let sync_service = SyncServiceImpl::new(pool, publisher, kratos);
  let svc = SyncServiceServer::new(sync_service);

  // Start gRPC server
  let addr: SocketAddr = ([0, 0, 0, 0], config.server.port).into();
  tracing::info!("Sync service listening on {}", addr);

  Server::builder().add_service(svc).serve(addr).await?;

  Ok(())
}
