use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum ServerError {
  #[snafu(display("asset `{path}` not found"))]
  AssetNotFound { path: String },
  #[snafu(context(false), display("backup I/O failed"))]
  BackupIo { source: io::Error },
  #[snafu(context(false), display("failed to commit database transaction"))]
  DatabaseCommit { source: redb::CommitError },
  #[snafu(context(false), display("database storage error"))]
  DatabaseStorage { source: redb::StorageError },
  #[snafu(context(false), display("failed to open database table"))]
  DatabaseTable { source: redb::TableError },
  #[snafu(context(false), display("failed to begin database transaction"))]
  DatabaseTransaction { source: redb::TransactionError },
  #[snafu(display("execution `{id}` not found"))]
  ExecutionNotFound { id: String },
  #[snafu(display("frontend not built"))]
  FrontendMissing,
  #[snafu(display("too many requests, try again in a moment"))]
  RateLimited,
  #[snafu(display("sandbox unavailable"))]
  SandboxUnavailable,
  #[snafu(context(false), display("invalid snippet JSON"))]
  SnippetJson { source: serde_json::Error },
  #[snafu(display("snippet `{id}` not found"))]
  SnippetNotFound { id: String },
  #[snafu(display("snippet storage is full"))]
  StorageFull,
}

impl ServerError {
  fn status_code(&self) -> StatusCode {
    match self {
      Self::AssetNotFound { .. }
      | Self::ExecutionNotFound { .. }
      | Self::SnippetNotFound { .. } => StatusCode::NOT_FOUND,
      Self::BackupIo { .. }
      | Self::DatabaseCommit { .. }
      | Self::DatabaseStorage { .. }
      | Self::DatabaseTable { .. }
      | Self::DatabaseTransaction { .. }
      | Self::FrontendMissing
      | Self::SnippetJson { .. } => StatusCode::INTERNAL_SERVER_ERROR,
      Self::RateLimited => StatusCode::TOO_MANY_REQUESTS,
      Self::SandboxUnavailable => StatusCode::SERVICE_UNAVAILABLE,
      Self::StorageFull => StatusCode::INSUFFICIENT_STORAGE,
    }
  }
}

impl IntoResponse for ServerError {
  fn into_response(self) -> Response {
    let body = self.to_string();

    (self.status_code(), Extension(Arc::new(self)), body).into_response()
  }
}
