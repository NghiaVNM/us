//! Event store implementation.

use sqlx::{postgres::PgRow, PgPool, Row};
use uuid::Uuid;

use crate::{
  error::{Error, Result},
  event::Event,
  vclock::VectorClock,
};

/// Result of appending an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppendOutcome {
  /// The event was stored.
  Stored,
  /// The same event (same user and id) was already stored; nothing changed.
  Duplicate,
  /// The event's counter is not the next one for its device.
  OutOfOrder,
}

/// Event store for CRDT operations.
pub struct EventStore {
  pool: PgPool,
}

impl EventStore {
  /// Create a new event store.
  pub fn new(pool: PgPool) -> Self {
    Self { pool }
  }

  /// Append an event to the store, owned by `user_id`.
  ///
  /// An event is stored only when its counter is the next one for its device.
  /// Retrying an event that is already stored is reported as `Duplicate`.
  pub async fn append(&self, user_id: Uuid, event: &Event) -> Result<AppendOutcome> {
    let vclock_json = serde_json::to_value(&event.vclock)?;
    let counter = i64::try_from(event.vclock.get(&event.device_id))
      .map_err(|_| Error::InvalidEvent("device counter exceeds i64::MAX".into()))?;

    let result = sqlx::query(
      r#"
      INSERT INTO sync_events (
        id, user_id, record_id, record_type, operation,
        vclock, device_id, payload, timestamp
      )
      SELECT $1::uuid, $2::uuid, $3::uuid, $4::text, $5::text,
             $6::jsonb, $7::text, $8::bytea, $9::timestamptz
      WHERE $10::bigint = 1 + COALESCE (
        (SELECT MAX(device_counter) FROM sync_events
          WHERE user_id = $2::uuid AND device_id = $7::text),
        0
      )
      ON CONFLICT DO NOTHING
      "#,
    )
    .bind(event.id)
    .bind(user_id)
    .bind(event.record_id)
    .bind(serde_json::to_string(&event.record_type)?)
    .bind(serde_json::to_string(&event.operation)?)
    .bind(vclock_json)
    .bind(&event.device_id)
    .bind(&event.payload)
    .bind(event.timestamp)
    .bind(counter)
    .execute(&self.pool)
    .await?;

    if result.rows_affected() == 1 {
      return Ok(AppendOutcome::Stored);
    }

    // Nothing inserted: either a retry of an event we already hold, or a
    // counter that is not the next one for this device.
    let exists: bool = sqlx::query_scalar(
      "SELECT EXISTS (SELECT 1 FROM sync_events WHERE user_id = $1 AND id = $2)",
    )
    .bind(user_id)
    .bind(event.id)
    .fetch_one(&self.pool)
    .await?;

    Ok(if exists {
      AppendOutcome::Duplicate
    } else {
      AppendOutcome::OutOfOrder
    })
  }

  /// Get all events for a record, scoped to `user_id`.
  pub async fn get_events(&self, user_id: Uuid, record_id: Uuid) -> Result<Vec<Event>> {
    let rows = sqlx::query(
      r#"
      SELECT id, record_id, record_type, operation,
              vclock, device_id, payload, timestamp
      FROM sync_events
      WHERE user_id = $1 AND record_id = $2
      ORDER BY timestamp ASC
      "#,
    )
    .bind(user_id)
    .bind(record_id)
    .fetch_all(&self.pool)
    .await?;

    Self::rows_to_events(rows)
  }

  /// Get the highest counter stored for a device, scoped to `user_id`.
  ///
  /// Returns an empty clock when the device has no events yet.
  pub async fn get_vclock(&self, user_id: Uuid, device_id: &str) -> Result<VectorClock> {
    let highest: Option<i64> = sqlx::query_scalar(
      "SELECT MAX(device_counter) FROM sync_events WHERE user_id = $1 AND device_id = $2",
    )
    .bind(user_id)
    .bind(device_id)
    .fetch_one(&self.pool)
    .await?;

    let mut vclock = VectorClock::new();
    if let Some(counter) = highest {
      vclock.observe(device_id, u64::try_from(counter).unwrap_or_default());
    }
    Ok(vclock)
  }

  /// Get events the client has not seen yet, scoped to `user_id`.
  ///
  /// An event is identified by its originating device and that device's own
  /// counter in the event's vector clock. The client has seen it when
  /// `client_clock[device] >= counter`. Results are ordered by that counter,
  /// so each device's events are delivered as a prefix of its pending events
  /// and pagination never skips one.
  pub async fn get_events_since(
    &self,
    user_id: Uuid,
    client_clock: &VectorClock,
    limit: i64,
  ) -> Result<Vec<Event>> {
    // Postgres compares counters as BIGINT, but a client may send any u64.
    let clamped: serde_json::Map<String, serde_json::Value> = client_clock
      .clocks()
      .iter()
      .map(|(device, &counter)| (device.clone(), counter.min(i64::MAX as u64).into()))
      .collect();
    let client_json = serde_json::Value::Object(clamped);

    let rows = sqlx::query(
      r#"
      SELECT id, record_id, record_type, operation,
             vclock, device_id, payload, timestamp
      FROM sync_events
      WHERE user_id = $1
        AND COALESCE((vclock #>> ARRAY['clock', device_id])::bigint, 0)
          > COALESCE(($2::jsonb ->> device_id)::bigint, 0)
      ORDER BY (vclock #>> ARRAY['clock', device_id])::bigint ASC,
                device_id ASC,
                created_at ASC
      LIMIT $3
      "#,
    )
    .bind(user_id)
    .bind(client_json)
    .bind(limit)
    .fetch_all(&self.pool)
    .await?;

    Self::rows_to_events(rows)
  }

  /// Map result rows into `Event`s.
  fn rows_to_events(rows: Vec<PgRow>) -> Result<Vec<Event>> {
    let mut events = Vec::with_capacity(rows.len());
    for row in rows {
      events.push(Event {
        id: row.try_get("id")?,
        record_id: row.try_get("record_id")?,
        record_type: serde_json::from_str(&row.try_get::<String, _>("record_type")?)?,
        operation: serde_json::from_str(&row.try_get::<String, _>("operation")?)?,
        vclock: serde_json::from_value(row.try_get("vclock")?)?,
        device_id: row.try_get("device_id")?,
        payload: row.try_get("payload")?,
        timestamp: row.try_get("timestamp")?,
      });
    }
    Ok(events)
  }
}
