//! Event store implementation.

use sqlx::{postgres::PgRow, PgPool, Row};
use uuid::Uuid;

use crate::{error::Result, event::Event, vclock::VectorClock};

/// Event store for CRDT operations.
pub struct EventStore {
  pool: PgPool,
}

impl EventStore {
  /// Create a new event store.
  pub fn new(pool: PgPool) -> Self {
    Self { pool }
  }

  /// Append an event to the store.
  pub async fn append(&self, user_id: Uuid, event: &Event) -> Result<()> {
    let vclock_json = serde_json::to_value(&event.vclock)?;

    sqlx::query(
      r#"
      INSERT INTO sync_events (
        id, user_id, record_id, record_type, operation,
        vclock, device_id, payload, timestamp
      )
      VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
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
    .execute(&self.pool)
    .await?;

    Ok(())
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

  /// Get vector clock for a device, scoped to `user_id`.
  pub async fn get_vclock(&self, user_id: Uuid, device_id: &str) -> Result<VectorClock> {
    let row = sqlx::query(
      r#"
      SELECT vclock
      FROM sync_events
      WHERE user_id = $1 AND device_id = $2
      ORDER BY timestamp DESC
      LIMIT 1
      "#,
    )
    .bind(user_id)
    .bind(device_id)
    .fetch_optional(&self.pool)
    .await?;

    match row {
      Some(row) => Ok(serde_json::from_value(row.try_get("vclock")?)?),
      None => Ok(VectorClock::new()),
    }
  }

  /// Get events the clients has not seen yet, scoped to `user_id`.
  ///
  /// An event is identified by its originating device and that device's own
  /// counter in the event's vector clock. The client has seen it when
  /// `client_clock[device] >= counter`. Results are ordered by that counter,
  /// so each device's events are delivered as a prefix of its pending events
  /// and pagination never skip one.
  pub async fn get_events_since(
    &self,
    user_id: Uuid,
    client_clock: &VectorClock,
    limit: i64,
  ) -> Result<Vec<Event>> {
    let client_json = serde_json::to_value(client_clock.clocks())?;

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
