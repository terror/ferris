use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum ServerError {
  #[snafu(display("asset `{path}` not found"))]
  AssetNotFound { path: String },
  #[snafu(display("frontend not built"))]
  FrontendMissing,
}

impl ServerError {
  fn status_code(&self) -> StatusCode {
    match self {
      Self::AssetNotFound { .. } => StatusCode::NOT_FOUND,
      Self::FrontendMissing => StatusCode::INTERNAL_SERVER_ERROR,
    }
  }
}

impl IntoResponse for ServerError {
  fn into_response(self) -> Response {
    let body = self.to_string();

    (self.status_code(), Extension(Arc::new(self)), body).into_response()
  }
}
