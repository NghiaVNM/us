//! Pull events handler.

use uuid::Uuid;

use us_protocol::{
  GetVectorClockRequest, GetVectorClockResponse, PullEventsRequest, PullEventsResponse,
};
use us_sync::store::EventStore;

use crate::{convert, error::Result};

/// Page size used when the client does not specify a limit.
const DEFAULT_PULL_LIMIT: u32 = 100;

/// Upper bound on page size, so one request cannot load unbounded rows.
const MAX_PULL_LIMIT: u32 = 1000;

/// Handle pull events request.
pub async fn handle_pull_events(
  store: &EventStore,
  user_id: Uuid,
  request: PullEventsRequest,
) -> Result<PullEventsResponse> {
  let client_vclock = request
    .vclock
    .as_ref()
    .map(convert::proto_to_vclock)
    .unwrap_or_default();

  let limit = match request.limit {
    0 => DEFAULT_PULL_LIMIT,
    n => n.min(MAX_PULL_LIMIT),
  } as usize;

  // Fetch one extra row to learn whether another page exists.
  let mut events = store
    .get_events_since(user_id, &client_vclock, limit as i64 + 1)
    .await?;
  let has_more = events.len() > limit;
  events.truncate(limit);

  // Advance the client's clock by exactly the events being delivered.
  let mut vclock = client_vclock;
  for event in &events {
    vclock.observe(&event.device_id, event.vclock.get(&event.device_id));
  }

  Ok(PullEventsResponse {
    events: events.iter().map(convert::event_to_proto).collect(),
    vclock: Some(convert::vclock_to_proto(&vclock)),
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
