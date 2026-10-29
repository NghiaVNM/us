//! Us sync library - CRDT-based event sourcing for offline-first sync.

pub mod error;
pub mod event;
pub mod merge;
pub mod publisher;
pub mod store;
pub mod vclock;

pub use error::{Error, Result};
pub use event::{Event};
pub use merge::Merger;
pub use publisher::EventPublisher;
pub use store::EventStore;
pub use vclock::VectorClock;