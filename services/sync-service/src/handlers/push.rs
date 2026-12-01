//! Push events handler.

use uuid::Uuid;

use us_protocol::{PushEventsRequest, PushEventsResponse};
use us_sync::{store::EventStore, EventPublisher};

use crate::{convert, error::Result};

/// Handle push event request.
pub async fn handle_push_events(
  store: &EventStore,
  publisher: &EventPublisher,
  user_id: Uuid,
  request: PushEventsRequest,
) -> Result<PushEventsResponse> {
  let device_id = request.device_id;
  let mut accepted = 0;
  let mut stored_events = Vec::new();

  // Convert and store each event
  for proto_event in request.events {
    match convert::proto_to_event(proto_event) {
      Ok(event) => {
        store.append(user_id, &event).await?;
        stored_events.push(event);
        accepted += 1;
      }
      Err(e) => {
        tracing::warn!("Failed to convert event: {}", e);
        // Continue processing other events
      }
    }
  }

  // Publish events to NATS
  if !stored_events.is_empty() {
    if let Err(e) = publisher.publish_batch(user_id, &stored_events).await {
      tracing::error!("Failed to publish events to NATS: {}", e);
      // Don't fail the request - events are stored in DB
    } else {
      tracing::info!("Published {} events to NATS", stored_events.len());
    }
  }

  // Get updated vector clock for device
  let vclock = store.get_vclock(user_id, &device_id).await?;
  let proto_vclock = convert::vclock_to_proto(&vclock);

  Ok(PushEventsResponse {
    accepted,
    vclock: Some(proto_vclock),
  })
}
