//! EventStore integration test with real PostgreSQL.

use us_sync::{
  event::{Event, Operation, RecordType},
  store::EventStore,
  vclock::VectorClock,
};
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  // Connect to database
  let pool = sqlx::postgres::PgPoolOptions::new()
    .max_connections(5)
    .connect("postgres://us:dev_password_change_in_prod@localhost:5432/sync")
    .await?;

  let store = EventStore::new(pool);
  let user_id = Uuid::now_v7();

  // Create test event
  let record_id = Uuid::now_v7();
  let mut vclock = VectorClock::new();
  vclock.increment("device1");

  let event = Event::new(
    record_id,
    RecordType::Note,
    Operation::Create,
    vclock,
    "device1".to_string(),
    b"test payload".to_vec(),
  );

  // Test append
  println!("Appending event...");
  store.append(user_id, &event).await?;
  println!("✅ Event appended: {}", event.id);

  // Test get_events
  println!("Fetching events...");
  let events = store.get_events(user_id, record_id).await?;
  println!("✅ Found {} events", events.len());
  assert_eq!(events.len(), 1);
  assert_eq!(events[0].id, event.id);

  // Test get_vclock
  println!("Fetching vclock...");
  let vclock = store.get_vclock(user_id, "device1").await?;
  println!("✅ VClock for device1: {:?}", vclock);

  println!("\n🎉 All EventStore tests passed!");

  Ok(())
}
