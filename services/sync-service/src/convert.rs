//! Type conversions between protobuf and internal types.

use us_protocol::{
  Operation as ProtoOperation, RecordType as ProtoRecordType, SyncEvent as ProtoEvent,
  VectorClock as ProtoVectorClock,
};
use us_sync::{
  event::{Event, Operation, RecordType},
  vclock::VectorClock,
};
use uuid::Uuid;

use crate::error::{Error, Result};

/// Convert protobuf Operation to internal Operation.
pub fn proto_to_operation(op: i32) -> Result<Operation> {
  match ProtoOperation::try_from(op) {
    Ok(ProtoOperation::Unspecified) => Err(Error::InvalidRequest("Operation unspecified".into())),
    Ok(ProtoOperation::Create) => Ok(Operation::Create),
    Ok(ProtoOperation::Update) => Ok(Operation::Update),
    Ok(ProtoOperation::Delete) => Ok(Operation::Delete),
    Err(_) => Err(Error::InvalidRequest(format!("Invalid operation: {}", op))),
  }
}

/// Convert internal Operation to protobuf Operation.
pub fn operation_to_proto(op: Operation) -> i32 {
  match op {
    Operation::Create => ProtoOperation::Create as i32,
    Operation::Update => ProtoOperation::Update as i32,
    Operation::Delete => ProtoOperation::Delete as i32,
  }
}

/// Convert protobuf RecordType to internal RecordType.
pub fn proto_to_record_type(rt: i32) -> Result<RecordType> {
  match ProtoRecordType::try_from(rt) {
    Ok(ProtoRecordType::Unspecified) => Err(Error::InvalidRequest("RecordType unspecified".into())),
    Ok(ProtoRecordType::CalendarEvent) => Ok(RecordType::CalendarEvent),
    Ok(ProtoRecordType::Todo) => Ok(RecordType::Todo),
    Ok(ProtoRecordType::Note) => Ok(RecordType::Note),
    Ok(ProtoRecordType::Contact) => Ok(RecordType::Contact),
    Ok(ProtoRecordType::Photo) => Ok(RecordType::Photo),
    Err(_) => Err(Error::InvalidRequest(format!(
      "Invalid record type: {}",
      rt
    ))),
  }
}

/// Convert internal RecordType to protobuf RecordType.
pub fn record_type_to_proto(rt: RecordType) -> i32 {
  match rt {
    RecordType::CalendarEvent => ProtoRecordType::CalendarEvent as i32,
    RecordType::Todo => ProtoRecordType::Todo as i32,
    RecordType::Note => ProtoRecordType::Note as i32,
    RecordType::Contact => ProtoRecordType::Contact as i32,
    RecordType::Photo => ProtoRecordType::Photo as i32,
  }
}

/// Convert protobuf VectorClock to internal VectorClock.
pub fn proto_to_vclock(proto: &ProtoVectorClock) -> VectorClock {
  VectorClock::from_clocks(proto.clocks.clone())
}

/// Convert internal VectorClock to protobuf VectorClock.
pub fn vclock_to_proto(vclock: &VectorClock) -> ProtoVectorClock {
  ProtoVectorClock {
    clocks: vclock.clocks().clone(),
  }
}

/// Convert protobuf SyncEvent to internal Event.
pub fn proto_to_event(proto: ProtoEvent) -> Result<Event> {
  let id = Uuid::parse_str(&proto.id)
    .map_err(|e| Error::InvalidRequest(format!("Invalid event ID: {}", e)))?;

  let record_id = Uuid::parse_str(&proto.record_id)
    .map_err(|e| Error::InvalidRequest(format!("Invalid record ID: {}", e)))?;

  let record_type = proto_to_record_type(proto.record_type)?;
  let operation = proto_to_operation(proto.operation)?;

  let vclock = proto
    .vclock
    .as_ref()
    .map(proto_to_vclock)
    .ok_or_else(|| Error::InvalidRequest("Invalid vlock".into()))?;

  // The event's own counter identifies it, and is stored as BIGINT.
  let own_counter = vclock.get(&proto.device_id);
  if own_counter == 0 || i64::try_from(own_counter).is_err() {
    return Err(Error::InvalidRequest(format!(
      "Event vclock must hold a counter between 1 and {} for device '{}'",
      i64::MAX,
      proto.device_id
    )));
  }

  let timestamp = proto
    .timestamp
    .as_ref()
    .and_then(|ts| time::OffsetDateTime::from_unix_timestamp(ts.seconds).ok())
    .ok_or_else(|| Error::InvalidRequest("Invalid timestamp".into()))?;

  Ok(Event {
    id,
    record_id,
    record_type,
    operation,
    vclock,
    device_id: proto.device_id,
    payload: proto.payload.to_vec(),
    timestamp,
  })
}

/// Convert internal Event to protobuf SyncEvent.
pub fn event_to_proto(event: &Event) -> ProtoEvent {
  ProtoEvent {
    id: event.id.to_string(),
    record_id: event.record_id.to_string(),
    record_type: record_type_to_proto(event.record_type),
    operation: operation_to_proto(event.operation),
    vclock: Some(vclock_to_proto(&event.vclock)),
    device_id: event.device_id.clone(),
    payload: event.payload.clone().into(),
    timestamp: Some(prost_types::Timestamp {
      seconds: event.timestamp.unix_timestamp(),
      nanos: 0,
    }),
  }
}
