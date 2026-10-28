//! Push events handler.

use us_protocol::{PushEventsRequest, PushEventsResponse};
use us_sync::store::EventStore;

use crate::error::Result;

/// Handle push event request.
pub async fn handle_push_events(
  _store: &EventStore,
  _request: PushEventsRequest,
) -> Result<PushEventsResponse> {
  // TODO: Implement push event logic
  // 1. Convert protobuf events to internal Event type
  // 2. Store events in EventStore
  // 3. Return accepted count and updated vclock

  Ok(PushEventsResponse {
    accepted: 0,
    vclock: None,
  })
}