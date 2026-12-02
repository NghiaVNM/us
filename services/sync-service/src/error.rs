//! Sync service error types.

use tonic::{Code, Status};

/// Sync service result type.
pub type Result<T> = std::result::Result<T, Error>;

/// Sync service errors.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// Database error.
  #[error("Database error: {0}")]
  Database(#[from] us_sync::error::Error),

  /// Invalid request.
  #[error("Invalid request: {0}")]
  InvalidRequest(String),

  /// Caller could not be authenticated.
  #[error("Unauthenticated: {0}")]
  Unauthenticated(String),

  /// Internal error.
  #[error("Internal error: {0}")]
  Internal(String),

  /// A dependency (e.g. Kratos) could not be reached.
  #[error("Unavailable: {0}")]
  Unavailable(String),
}

impl From<Error> for Status {
  fn from(err: Error) -> Self {
    match err {
      Error::Database(e) => Status::new(Code::Internal, format!("Database error: {}", e)),
      Error::InvalidRequest(msg) => Status::new(Code::InvalidArgument, msg),
      Error::Unauthenticated(msg) => Status::new(Code::Unauthenticated, msg),
      Error::Internal(msg) => Status::new(Code::Internal, msg),
      Error::Unavailable(msg) => Status::new(Code::Unavailable, msg),
    }
  }
}

impl From<sqlx::Error> for Error {
  fn from(err: sqlx::Error) -> Self {
    Error::Internal(format!("SQLx error: {}", err))
  }
}

impl From<us_service_kit::Error> for Error {
  fn from(err: us_service_kit::Error) -> Self {
    match err {
      us_service_kit::Error::Auth(msg) => Error::Unauthenticated(msg),
      other => Error::Unavailable(other.to_string()),
    }
  }
}
