//! NATS event publisher for sync events.

use async_nats::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{error::Result, event::Event};

/// NATS event publisher.
#[derive(Clone)]
pub struct EventPublisher {
  client: Client,
}

/// CloudEvents-inspired sync event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncEvent {
  /// Event ID
  pub id: String,
  /// Event type
  #[serde(rename = "type")]
  pub event_type: String,
  /// Event source
  pub source: String,
  /// Event timestamp (RFC3339)
  pub time: String,
  /// Event data
  pub data: SyncEventData,
}

/// Sync event data payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncEventData {
  pub user_id: String,
  pub device_id: String,
  pub record_type: String,
  pub record_id: String,
  pub clock: HashMap<String, u64>,
  pub operation: String,
}

impl EventPublisher {
  /// Create a new event publisher.
  pub fn new(client: Client) -> Self {
    Self { client }
  }

  /// Connect to NATS server.
  pub async fn connect(url: &str) -> Result<Self> {
    let client = async_nats::connect(url)
      .await
      .map_err(|e| crate::error::Error::InvalidEvent(format!("NATS connection failed: {}", e)))?;
    Ok(Self::new(client))
  }

  /// Publish a sync event, namespaced by owning `user_id`.
  pub async fn publish(&self, user_id: Uuid, event: &Event) -> Result<()> {
    let sync_event = self.to_sync_event(user_id, event);
    let subject = self.build_subject(user_id, &event.device_id, &format!("{:?}", &event.record_type));

    let payload = serde_json::to_vec(&sync_event)?;

    self.client
      .publish(subject, payload.into())
      .await
      .map_err(|e| crate::error::Error::InvalidEvent(format!("Failed to publish event: {}", e)))?;

    Ok(())
  }

  /// Publish multiple events.
  pub async fn publish_batch(&self, user_id: Uuid, events: &[Event]) -> Result<()> {
    for event in events {
      self.publish(user_id, event).await?;
    }
    Ok(())
  }

  /// Build NATS subject, namespaced by user to prevent cross-tenant delivery.
  fn build_subject(&self, user_id: Uuid, device_id: &str, record_type: &str) -> String {
    format!("sync.events.{}.{}.{}", user_id, device_id, record_type)
  }

  /// Convert internal Event to SyncEvent.
  fn to_sync_event(&self, user_id: Uuid, event: &Event) -> SyncEvent {
    SyncEvent {
      id: Uuid::now_v7().to_string(),
      event_type: "sync.event.created".to_string(),
      source: "sync-service".to_string(),
      time: event
        .timestamp
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default(),
      data: SyncEventData {
        user_id: user_id.to_string(),
        device_id: event.device_id.clone(),
        record_type: format!("{:?}", event.record_type),
        record_id: event.record_id.to_string(),
        clock: event.vclock.clocks().clone(),
        operation: format!("{:?}", event.operation),
      },
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_build_subject() {
    let client = async_nats::Client::default();
    let publisher = EventPublisher::new(client);
    let user_id = Uuid::nil();

    let subject = publisher.build_subject(user_id, "device-123", "Note");
    assert_eq!(subject, "sync.events.{}.device-123.Note", user_id);
  }
}