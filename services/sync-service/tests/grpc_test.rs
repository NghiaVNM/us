//! Integration test for sync-service gRPC API.

use prost_types::Timestamp;
use std::collections::HashMap;
use tonic::metadata::MetadataValue;
use us_protocol::{
  sync::v1_tonic::sync_service_client::SyncServiceClient, Operation, PullEventsRequest,
  PushEventsRequest, RecordType, SyncEvent, VectorClock as ProtoVectorClock,
};

/// Wrap a message in a request carrying the Kratos session token.
fn authed<T>(message: T, token: &str) -> tonic::Request<T> {
  let mut request = tonic::Request::new(message);
  let value: MetadataValue<_> = format!("Bearer {token}")
    .parse()
    .expect("token is a valid header value");
  request.metadata_mut().insert("authorization", value);
  request
}

#[tokio::test]
#[ignore = "requires a running sync-service and SYNC_TEST_TOKEN (Kratos session token)"]
async fn test_push_and_pull() -> Result<(), Box<dyn std::error::Error>> {
  let token = std::env::var("SYNC_TEST_TOKEN")?;

  // Connect to sync-service
  let mut client = SyncServiceClient::connect("http://localhost:50051").await?;

  // Unique device per run so repeated runs do not pile up counter-1 events.
  let device_id = format!("test-device-{}", uuid::Uuid::now_v7());
  let record_id = uuid::Uuid::now_v7().to_string();

  // Create test event
  let mut vclock_map = HashMap::new();
  vclock_map.insert(device_id.clone(), 1);

  let event = SyncEvent {
    id: uuid::Uuid::now_v7().to_string(),
    record_id: record_id.clone(),
    record_type: RecordType::Note as i32,
    operation: Operation::Create as i32,
    vclock: Some(ProtoVectorClock { clocks: vclock_map }),
    device_id: device_id.clone(),
    payload: b"test note content".to_vec().into(),
    timestamp: Some(Timestamp {
      seconds: time::OffsetDateTime::now_utc().unix_timestamp(),
      nanos: 0,
    }),
  };

  // Push event
  println!("Pushing event...");
  let push_request = authed(
    PushEventsRequest {
      device_id: device_id.clone(),
      events: vec![event],
    },
    &token,
  );

  let push_response = client.push_events(push_request).await?;
  let push_result = push_response.into_inner();

  println!("Pushed {} events", push_result.accepted);
  assert_eq!(push_result.accepted, 1);

  // Pull events
  println!("Pulling events...");
  let pull_request = authed(
    PullEventsRequest {
      device_id: device_id.clone(),
      vclock: Some(ProtoVectorClock {
        clocks: HashMap::new(), // Empty vclock = get all events
      }),
      limit: 1000,
    },
    &token,
  );

  let pull_response = client.pull_events(pull_request).await?;
  let pull_result = pull_response.into_inner();

  println!("Pulled {} events", pull_result.events.len());
  assert!(!pull_result.events.is_empty());

  // Find the event we just pushed
  let pulled_event = pull_result
    .events
    .iter()
    .find(|e| e.record_id == record_id)
    .expect("Should find the pushed event");

  assert_eq!(pulled_event.record_id, record_id);
  assert_eq!(pulled_event.record_type, RecordType::Note as i32);
  assert_eq!(pulled_event.operation, Operation::Create as i32);

  println!("✅ Push and Pull test passed!");

  Ok(())
}
