//! Protocol buffer types of Us.

// Generated tonic clients return `Result<_, tonic::Status>`; the large `Err` is
// inherent to tonic and not ours to change.
#![allow(clippy::result_large_err)]

pub mod common {
  pub mod v1 {
    include!(concat!(
      env!("CARGO_MANIFEST_DIR"),
      "/../../gen/rust/us.common.v1.rs"
    ));
  }
}

pub mod keys {
  pub mod v1 {
    include!(concat!(
      env!("CARGO_MANIFEST_DIR"),
      "/../../gen/rust/us.keys.v1.rs"
    ));
  }
}

pub mod sync {
  pub mod v1 {
    // Include message types
    include!(concat!(
      env!("CARGO_MANIFEST_DIR"),
      "/../../gen/rust/us.sync.v1.rs"
    ));
  }

  // Include tonic generated code
  pub mod v1_tonic {
    pub use super::v1::*;

    include!(concat!(
      env!("CARGO_MANIFEST_DIR"),
      "/../../gen/rust/us.sync.v1.tonic.rs"
    ));
  }
}

// Re-export commonly used types.
pub use common::v1::{Error, Uuid};
pub use keys::v1::{KeyBundle, PublicKeys};

// Re-export sync types
pub use sync::v1::{
  GetVectorClockRequest, GetVectorClockResponse, Operation, PullEventsRequest, PullEventsResponse,
  PushEventsRequest, PushEventsResponse, RecordType, SyncEvent, VectorClock,
};
pub use sync::v1_tonic::{
  sync_service_client::SyncServiceClient,
  sync_service_server::{SyncService, SyncServiceServer},
};
