//! EventStore integration tests (require Postgres).
//!
//! Run with:
//!   DATABASE_URL=postgres://us:dev_password_change_in_prod@localhost:5432/sync \
//!     cargo test -p us-sync --test store
//!
//! `#[sqlx::test]` creates a fresh database per test and applies ./migrations.

use sqlx::PgPool;
use time::Duration;
use us_sync::{
  event::{Event, Operation, RecordType},
  store::{AppendOutcome, EventStore},
  vclock::VectorClock,
};
use uuid::Uuid;

/// Build an event from `device` whose own counter is `counter`.
fn event(device: &str, counter: u64) -> Event {
  let mut vclock = VectorClock::new();
  vclock.observe(device, counter);

  Event::new(
    Uuid::now_v7(),
    RecordType::Note,
    Operation::Create,
    vclock,
    device.to_string(),
    vec![counter as u8],
  )
}

// Build a client clock from `(device, counter)` pairs.
fn clock(entries: &[(&str, u64)]) -> VectorClock {
  let mut vclock = VectorClock::new();
  for (device, counter) in entries {
    vclock.observe(device, *counter);
  }
  vclock
}

#[sqlx::test(migrations = "./migrations")]
async fn users_cannot_see_each_others_events(pool: PgPool) {
  let store = EventStore::new(pool);
  let alice = Uuid::now_v7();
  let bob = Uuid::now_v7();

  let e = event("alice-phone", 1);
  store.append(alice, &e).await.unwrap();

  let alice_events = store
    .get_events_since(alice, &VectorClock::new(), 10)
    .await
    .unwrap();
  assert_eq!(alice_events.len(), 1);

  assert!(store
    .get_events_since(bob, &VectorClock::new(), 10)
    .await
    .unwrap()
    .is_empty());
  assert!(store.get_events(bob, e.record_id).await.unwrap().is_empty());
  assert_eq!(
    store.get_vclock(bob, "alice-phone").await.unwrap(),
    VectorClock::new()
  );
}

#[sqlx::test(migrations = "./migrations")]
async fn returns_only_unseen_events(pool: PgPool) {
  let store = EventStore::new(pool);
  let user = Uuid::now_v7();

  store.append(user, &event("alice-phone", 1)).await.unwrap();
  store.append(user, &event("alice-phone", 2)).await.unwrap();

  // Client has seen alice-phone:1 only.
  let unseen = store
    .get_events_since(user, &clock(&[("alice-phone", 1)]), 10)
    .await
    .unwrap();
  assert_eq!(unseen.len(), 1);
  assert_eq!(unseen[0].vclock.get("alice-phone"), 2);

  // Knowing about another device must not hide alice-phone:2
  // (regestion: the old jsonb `>` comparision dropped this event).
  let unseen = store
    .get_events_since(user, &clock(&[("alice-phone", 1), ("bob-phone", 1)]), 10)
    .await
    .unwrap();
  assert_eq!(unseen.len(), 1);

  // Fully caught up.
  let unseen = store
    .get_events_since(user, &clock(&[("alice-phone", 2)]), 10)
    .await
    .unwrap();
  assert!(unseen.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn pages_deliver_lowest_counters_first(pool: PgPool) {
  let store = EventStore::new(pool);
  let user = Uuid::now_v7();

  // Inserted out of order on purpose.
  for e in [
    event("alice-phone", 1),
    event("alice-phone", 2),
    event("bob-phone", 1),
  ] {
    assert_eq!(store.append(user, &e).await.unwrap(), AppendOutcome::Stored);
  }

  let page = store
    .get_events_since(user, &VectorClock::new(), 2)
    .await
    .unwrap();
  let got: Vec<_> = page
    .iter()
    .map(|e| (e.device_id.as_str(), e.vclock.get(&e.device_id)))
    .collect();

  assert_eq!(got, vec![("alice-phone", 1), ("bob-phone", 1)]);
}

#[sqlx::test(migrations = "./migrations")]
async fn retry_of_a_stored_event_is_acknowledged_once(pool: PgPool) {
  let store = EventStore::new(pool);
  let user = Uuid::now_v7();
  let e = event("alice-phone", 1);

  assert_eq!(store.append(user, &e).await.unwrap(), AppendOutcome::Stored);
  assert_eq!(
    store.append(user, &e).await.unwrap(),
    AppendOutcome::Duplicate
  );

  let stored = store
    .get_events_since(user, &VectorClock::new(), 10)
    .await
    .unwrap();
  assert_eq!(stored.len(), 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn gaps_and_stale_counters_are_rejected(pool: PgPool) {
  let store = EventStore::new(pool);
  let user = Uuid::now_v7();

  assert_eq!(
    store.append(user, &event("alice-phone", 1)).await.unwrap(),
    AppendOutcome::Stored
  );

  // Counter 3 skips 2.
  assert_eq!(
    store.append(user, &event("alice-phone", 3)).await.unwrap(),
    AppendOutcome::OutOfOrder
  );
  // A different event claiming counter 1 again.
  assert_eq!(
    store.append(user, &event("alice-phone", 1)).await.unwrap(),
    AppendOutcome::OutOfOrder
  );
  // The correct next counter is still accepted.
  assert_eq!(
    store.append(user, &event("alice-phone", 2)).await.unwrap(),
    AppendOutcome::Stored
  );

  // Other devices have their own sequence.
  assert_eq!(
    store.append(user, &event("bob-phone", 1)).await.unwrap(),
    AppendOutcome::Stored
  );
}

#[sqlx::test(migrations = "./migrations")]
async fn same_event_id_for_two_users_does_not_collide(pool: PgPool) {
  let store = EventStore::new(pool);
  let alice = Uuid::now_v7();
  let bob = Uuid::now_v7();
  let e = event("alice-phone", 1);

  assert_eq!(
    store.append(alice, &e).await.unwrap(),
    AppendOutcome::Stored
  );
  assert_eq!(store.append(bob, &e).await.unwrap(), AppendOutcome::Stored);

  assert_eq!(
    store
      .get_events_since(bob, &VectorClock::new(), 10)
      .await
      .unwrap()
      .len(),
    1
  );
}

#[sqlx::test(migrations = "./migrations")]
async fn vclock_is_highest_counter_not_latest_timestamp(pool: PgPool) {
  let store = EventStore::new(pool);
  let user = Uuid::now_v7();

  let first = event("w", 1);
  let mut second = event("w", 2);
  // The client reports an older timestamp for the newer event.
  second.timestamp = first.timestamp - Duration::hours(1);

  store.append(user, &first).await.unwrap();
  store.append(user, &second).await.unwrap();

  assert_eq!(store.get_vclock(user, "w").await.unwrap().get("w"), 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn counters_beyond_bigint_are_handled(pool: PgPool) {
  let store = EventStore::new(pool);
  let user = Uuid::now_v7();

  store.append(user, &event("alice-phone", 1)).await.unwrap();

  // A counter that cannot be stored is rejected, not a database error.
  assert!(store
    .append(user, &event("alice-phone", u64::MAX))
    .await
    .is_err());

  // A client claiming u64::MAX has simply seen everything; pull must not fail.
  let unseen = store
    .get_events_since(user, &clock(&[("alice-phone", u64::MAX)]), 10)
    .await
    .unwrap();
  assert!(unseen.is_empty());
}
