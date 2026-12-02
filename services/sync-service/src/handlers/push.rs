//! Push events handler.

use uuid::Uuid;

use us_protocol::{PushEventsRequest, PushEventsResponse};
use us_sync::{
  store::{AppendOutcome, EventStore},
  EventPublisher,
};

use crate::{convert, error::Result};

/// Handle push event request.
///
/// `accepted` counts events that are stored, including retries of events that
/// were already stored. Events with a gap or stale counter are skipped; the
/// returned vector clock tells the client where to resume.
pub async fn handle_push_events(
  store: &EventStore,
  publisher: &EventPublisher,
  user_id: Uuid,
  request: PushEventsRequest,
) -> Result<PushEventsResponse> {
  let device_id = request.device_id;
  let mut accepted = 0;
  let mut stored_events = Vec::new();

  for proto_event in request.events {
    let event = match convert::proto_to_event(proto_event) {
      Ok(event) => event,
      Err(e) => {
        tracing::warn!("Rejected malformed event: {}", e);
        continue;
      }
    };

    match store.append(user_id, &event).await? {
      AppendOutcome::Stored => {
        accepted += 1;
        stored_events.push(event);
      }
      // A retry of an event we already hold: acknowledge it, publish nothing.
      AppendOutcome::Duplicate => accepted += 1,
      AppendOutcome::OutOfOrder => tracing::warn!(
        device = %event.device_id,
        counter = event.vclock.get(&event.device_id),
        "Rejected out-of-order event"
      ),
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

  // Highest counter stored for this device
  let vclock = store.get_vclock(user_id, &device_id).await?;
  let proto_vclock = convert::vclock_to_proto(&vclock);

  Ok(PushEventsResponse {
    accepted,
    vclock: Some(proto_vclock),
  })
}
