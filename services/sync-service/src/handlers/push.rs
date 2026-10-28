//! Push events handler.

use us_protocol::{PushEventsRequest, PushEventsResponse};
use us_sync::store::EventStore;

use crate::{convert, error::Result};

/// Handle push event request.
pub async fn handle_push_events(
  store: &EventStore,
  request: PushEventsRequest,
) -> Result<PushEventsResponse> {
  let device_id = request.device_id;
  let mut accepted = 0;

  // Covert and store each event
  for proto_event in request.events {
    match convert::proto_to_event(proto_event) {
      Ok(event) => {
        store.append(&event).await?;
        accepted += 1;
      }
      Err(e) => {
        tracing::warn!("Failed to convert event: {}", e);
        // Continue processing other events
      }
    }
  }

  // Get updated vector clock for device
  let vclock = store.get_vclock(&device_id).await?;
  let proto_vclock = convert::vclock_to_proto(&vclock);

  Ok(PushEventsResponse {
    accepted,
    vclock: Some(proto_vclock),
  })
}