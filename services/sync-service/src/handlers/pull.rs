//! Pull events handler.

use uuid::Uuid;

use us_protocol::{
  PullEventsRequest, PullEventsResponse,
  GetVectorClockRequest, GetVectorClockResponse,
};
use us_sync::{store::EventStore, EventPublisher};

use crate::{convert, error::Result};

// Handle pull events request.
pub async fn handle_pull_events(
  store: &EventStore,
  publisher: &EventPublisher,
  user_id: Uuid,
  request: PullEventsRequest,
) -> Result<PullEventsResponse> {
  let device_id = request.device_id;

  // Get events since client's vector clock
  let client_vclock = request.vclock
    .as_ref()
    .map(convert::proto_to_vclock)
    .unwrap_or_else(|| us_sync::vclock::VectorClock::new());

  let events = store.get_events_since(user_id, &client_vclock).await?;

  // Apply limit if specified
  let limit = request.limit.max(1) as usize;
  let (events_to_send, has_more) = if limit > 0 && events.len() > limit {
    (events[..limit].to_vec(), true)
  } else {
    (events.clone(), false)
  };

  // Publish pulled events to NATS (for real-time sync to other devices)
  if !events_to_send.is_empty() {
    if let Err(e) = publisher.publish_batch(user_id, &events_to_send).await {
      tracing::error!("Failed to publish pulled events to NATS: {}", e);
      // Don't fail the request
    } else {
      tracing::debug!("Published {} pulled events to NATS", events_to_send.len());
    }
  }

  // Convert internal events to protobuf
  let proto_events: Vec<_> = events_to_send
    .iter()
    .map(convert::event_to_proto)
    .collect();

  // Get server's current vector clock
  let server_vclock = store.get_vclock(user_id, &device_id).await?;
  let proto_vclock = convert::vclock_to_proto(&server_vclock);

  Ok(PullEventsResponse {
    events: proto_events,
    vclock: Some(proto_vclock),
    has_more,
  })
}

/// Handle get vector clock request.
pub async fn handle_get_vector_clock(
  store: &EventStore,
  user_id: Uuid,
  request: GetVectorClockRequest,
) -> Result<GetVectorClockResponse> {
  let vclock = store.get_vclock(user_id, &request.device_id).await?;
  let proto_vclock = convert::vclock_to_proto(&vclock);

  Ok(GetVectorClockResponse {
    vclock: Some(proto_vclock),
  })
}