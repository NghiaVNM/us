//! gRPC service implementation.

use sqlx::PgPool;
use tonic::{Request, Response, Status};
use us_protocol::{
  sync::v1_tonic::sync_service_server::SyncService,
  PushEventsRequest, PushEventsResponse,
  PullEventsRequest, PullEventsResponse,
  GetVectorClockRequest, GetVectorClockResponse,
};
use us_service_kit::kratos::KratosClient;
use us_sync::{store::EventStore, EventPublisher};
use uuid::Uuid;

use crate::{error::Error, handlers};

/// Sync service implementation.
pub struct SyncServiceImpl {
  store: EventStore,
  publisher: EventPublisher,
  kratos: KratosClient,
}

impl SyncServiceImpl {
  /// Create a new sync service.
  pub fn new(pool: PgPool, publisher: EventPublisher, kratos: KratosClient) -> Self {
    Self {
      store: EventStore::new(pool),
      publisher,
      kratos,
    }
  }

  /// Authenticate an incoming request and return the caller's user ID.
  ///
  /// Expects an `authorization: Bearer <kratos-session-token>` metadata
  /// entry. Native/gRPC clients authenticate with Kratos session tokens
  /// rather than browser cookies.
  async fn authenticate<T>(&self, request: &Request<T>) -> Result<Uuid, Error> {
    let token = request
      .metadata()
      .get("authorization")
      .and_then(|v| v.to_str().ok())
      .and_then(|v| v.strip_prefix("Bearer "))
      .ok_or_else(|| Error::Unauthenticated("Missing authorization token".into()))?;

    let session = self.kratos.whoami_token(token).await?;

    Uuid::parse_str(&session.identity.id)
      .map_err(|e| Error::Unauthenticated(format!("Invalid identity ID: {}", e)))
  }
}

#[tonic::async_trait]
impl SyncService for SyncServiceImpl {
  async fn push_events(
    &self,
    request: Request<PushEventsRequest>,
  ) -> Result<Response<PushEventsResponse>, Status> {
    let user_id = self.authenticate(&request).await?;

    handlers::push::handle_push_events(&self.store, &self.publisher, user_id, request.into_inner())
      .await
      .map(Response::new)
      .map_err(Into::into)
  }

  async fn pull_events(
    &self,
    request: Request<PullEventsRequest>,
  ) -> Result<Response<PullEventsResponse>, Status> {
    let user_id = self.authenticate(&request).await?;

    handlers::pull::handle_pull_events(&self.store, &self.publisher, user_id, request.into_inner())
      .await
      .map(Response::new)
      .map_err(Into::into)
  }

  async fn get_vector_clock(
    &self,
    request: Request<GetVectorClockRequest>,
  ) -> Result<Response<GetVectorClockResponse>, Status> {
    let user_id = self.authenticate(&request).await?;

    handlers::pull::handle_get_vector_clock(&self.store, user_id, request.into_inner())
      .await
      .map(Response::new)
      .map_err(Into::into)
  }
}