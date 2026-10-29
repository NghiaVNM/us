//! gRPC service implementation.

use sqlx::PgPool;
use tonic::{Request, Response, Status};
use us_protocol::{
  sync::v1_tonic::sync_service_server::SyncService,
  PushEventsRequest, PushEventsResponse,
  PullEventsRequest, PullEventsResponse,
  GetVectorClockRequest, GetVectorClockResponse,
};
use us_sync::{store::EventStore, EventPublisher};

use crate::handlers;

/// Sync service implementation.
pub struct SyncServiceImpl {
  store: EventStore,
  publisher: EventPublisher,
}

impl SyncServiceImpl {
  /// Create a new sync service.
  pub fn new(pool: PgPool, publisher: EventPublisher) -> Self {
    Self {
      store: EventStore::new(pool),
      publisher,
    }
  }
}

#[tonic::async_trait]
impl SyncService for SyncServiceImpl {
  async fn push_events(
    &self,
    request: Request<PushEventsRequest>,
  ) -> Result<Response<PushEventsResponse>, Status> {
    handlers::push::handle_push_events(&self.store, &self.publisher, request.into_inner())
      .await
      .map(Response::new)
      .map_err(Into::into)
  }

  async fn pull_events(
    &self,
    request: Request<PullEventsRequest>,
  ) -> Result<Response<PullEventsResponse>, Status> {
    handlers::pull::handle_pull_events(&self.store, &self.publisher, request.into_inner())
      .await
      .map(Response::new)
      .map_err(Into::into)
  }

  async fn get_vector_clock(
    &self,
    request: Request<GetVectorClockRequest>,
  ) -> Result<Response<GetVectorClockResponse>, Status> {
    handlers::pull::handle_get_vector_clock(&self.store, request.into_inner())
      .await
      .map(Response::new)
      .map_err(Into::into)
  }
}