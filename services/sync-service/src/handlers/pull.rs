//! Pull events handler.

use us_protocol::{
  PullEventsRequest, PullEventsResponse,
  GetVectorClockRequest, GetVectorClockResponse,
};
use us_sync::store::EventStore;

use crate::error::Result;

// Handle pull events request.
pub async fn handle_pull_events(
  _store: &EventStore,
  _request: PullEventsRequest,
) -> Result<PullEventsResponse> {
  // TODO: Implement pull events logic
  // 1. Get events since client's vclock
  // 2. Convert internal Events to protobuf
  // 3. Return events and updated vclock

  Ok(PullEventsResponse {
    events: vec![],
    vclock: None,
    has_more: false,
  })
}

/// Handle get vector clock request.
pub async fn handle_get_vector_clock(
  store: &EventStore,
  request: GetVectorClockRequest,
) -> Result<GetVectorClockResponse> {
  let vclock = store.get_vclock(&request.device_id).await?;

  // Convert internal VectorClock to protobuf
  // TODO: Add method to VectorClock to get clocks map
  let mut clocks = std::collections::HashMap::new();
  // For now, return empty until we add the getter method

  let proto_vclock = us_protocol::VectorClock {
    clocks,
  };

  Ok(GetVectorClockResponse {
    vclock: Some(proto_vclock),
  })
}