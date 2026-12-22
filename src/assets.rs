use super::*;

#[derive(RustEmbed)]
#[allow_missing = true]
#[folder = "www/dist"]
pub(crate) struct Assets;

impl Assets {
  const HASHED: &str = "assets/";

  const INDEX: &str = "index.html";

  pub(crate) fn respond(uri: &Uri) -> Response {
    let path = uri.path().trim_start_matches('/');

    if let Some(file) = Self::get(path) {
      return Self::response(path, file);
    }

    if path.starts_with(Self::HASHED) {
      return StatusCode::NOT_FOUND.into_response();
    }

    match Self::get(Self::INDEX) {
      Some(file) => Self::response(Self::INDEX, file),
      None => StatusCode::NOT_FOUND.into_response(),
    }
  }

  fn response(path: &str, file: EmbeddedFile) -> Response {
    let cache_control = if path.starts_with(Self::HASHED) {
      "public, max-age=31536000, immutable"
    } else {
      "no-cache"
    };

    (
      [
        (header::CACHE_CONTROL, cache_control),
        (header::CONTENT_TYPE, file.metadata.mimetype()),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
      ],
      file.data,
    )
      .into_response()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn respond() {
    #[track_caller]
    fn case(path: &str, status: StatusCode, cache_control: Option<&str>) {
      let response = Assets::respond(&path.parse::<Uri>().unwrap());

      assert_eq!(response.status(), status);

      assert_eq!(
        response
          .headers()
          .get(header::CACHE_CONTROL)
          .map(|value| value.to_str().unwrap()),
        cache_control,
      );
    }

    let asset = Assets::iter()
      .find(|path| path.starts_with(Assets::HASHED))
      .unwrap();

    case("/", StatusCode::OK, Some("no-cache"));
    case("/foo", StatusCode::OK, Some("no-cache"));
    case("/assets/foo", StatusCode::NOT_FOUND, None);
    case(
      &format!("/{asset}"),
      StatusCode::OK,
      Some("public, max-age=31536000, immutable"),
    );
  }
}
