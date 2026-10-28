//! Integration test for sync-service gRPC API.

use us_protocol::{
  sync::v1_tonic::sync_service_client::SyncServiceClient,
  GetVectorClockRequest, PushEventsRequest, PullEventsRequest,
  SyncEvent, VectorClock as ProtoVectorClock,
  Operation, RecordType,
};
use prost_types::Timestamp;
use std::collections::HashMap;

#[tokio::test]
async fn test_get_vector_clock() -> Result<(), Box<dyn std::error::Error>> {
  // Connect to sync-service
  let mut client = SyncServiceClient::connect("http://localhost:50051").await?;

  let device_id = "test-device-2".to_string();
  let record_id = uuid::Uuid::now_v7().to_string();

  // Create test event
  let mut vclock_map = HashMap::new();
  vclock_map.insert(device_id.clone(), 1);

  let event = SyncEvent {
    id: uuid::Uuid::now_v7().to_string(),
    record_id: record_id.clone(),
    record_type: RecordType::Note as i32,
    operation: Operation::Create as i32,
    vclock: Some(ProtoVectorClock {
      clocks: vclock_map,
    }),
    device_id: device_id.clone(),
    payload: b"test note content".to_vec().into(),
    timestamp: Some(Timestamp {
      seconds: chrono::Utc::now().timestamp(),
      nanos: 0,
    }),
  };

  // Push event
  println!("Pushing event...");
  let push_request = tonic::Request::new(PushEventsRequest {
    device_id: device_id.clone(),
    events: vec![event],
  });

  let push_response = client.push_events(push_request).await?;
  let push_result = push_response.into_inner();

  println!("Pushed {} events", push_result.accepted);
  assert_eq!(push_result.accepted, 1);

  // Pull events
  println!("Pulling events...");
  let pull_request = tonic::Request::new(PullEventsRequest {
    device_id: device_id.clone(),
    vclock: Some(ProtoVectorClock {
      clocks: HashMap::new(), // Empty vclock = get all events
    }),
    limit: 10,
  });

  let pull_response = client.pull_events(pull_request).await?;
  let pull_result = pull_response.into_inner();

  println!("Pulled {} events", pull_result.events.len());
  assert!(pull_result.events.len() > 0);

  // Find the event we just pushed
  let pulled_event = pull_result.events
    .iter()
    .find(|e| e.record_id == record_id)
    .expect("Should find the pushed event");

  assert_eq!(pulled_event.record_id, record_id);
  assert_eq!(pulled_event.record_type, RecordType::Note as i32);
  assert_eq!(pulled_event.operation, Operation::Create as i32);

  println!("✅ Push and Pull test passed!");

  Ok(())
}