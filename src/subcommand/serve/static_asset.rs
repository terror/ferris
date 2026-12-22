use {super::*, rust_embed::RustEmbed};

#[derive(RustEmbed)]
#[allow_missing = true]
#[folder = "www/dist"]
struct StaticAssets;

pub(crate) struct StaticAsset {
  cache_control: &'static str,
  content: Cow<'static, [u8]>,
  content_type: String,
}

impl StaticAsset {
  const HASHED: &str = "assets/";

  const INDEX: &str = "index.html";

  const TITLE: &str = "<title>ferris</title>";

  pub(crate) fn get(path: &str) -> ServerResult<Self> {
    let hashed = path.starts_with(Self::HASHED);

    let file = match StaticAssets::get(path) {
      Some(file) => file,
      None if hashed => {
        return Err(server_error::AssetNotFound { path }.build());
      }
      None => {
        StaticAssets::get(Self::INDEX).context(server_error::FrontendMissing)?
      }
    };

    Ok(Self {
      cache_control: if hashed {
        "public, max-age=31536000, immutable"
      } else {
        "no-cache"
      },
      content_type: file.metadata.mimetype().into(),
      content: file.data,
    })
  }

  pub(crate) fn with_preview(self, preview: &Preview) -> Self {
    let content = str::from_utf8(&self.content)
      .unwrap()
      .replace(Self::TITLE, &preview.to_string());

    Self {
      content: content.into_bytes().into(),
      ..self
    }
  }
}

impl IntoResponse for StaticAsset {
  fn into_response(self) -> Response {
    (
      [
        (header::CACHE_CONTROL, self.cache_control),
        (header::CONTENT_TYPE, &self.content_type),
      ],
      self.content,
    )
      .into_response()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn get() {
    #[track_caller]
    fn case(path: &str, cache_control: &str, content_type: &str) {
      let asset = StaticAsset::get(path).unwrap();

      assert_eq!(asset.cache_control, cache_control);
      assert_eq!(asset.content_type, content_type);
    }

    let stylesheet = StaticAssets::iter()
      .find(|path| path.ends_with(".css"))
      .unwrap();

    case("", "no-cache", "text/html");
    case("foo", "no-cache", "text/html");
    case("icon.svg", "no-cache", "image/svg+xml");
    case(
      &stylesheet,
      "public, max-age=31536000, immutable",
      "text/css",
    );
  }

  #[test]
  fn missing_asset() {
    let Err(error) = StaticAsset::get("assets/foo") else {
      panic!("expected error");
    };

    assert_eq!(error.to_string(), "asset `assets/foo` not found");

    assert_eq!(error.into_response().status(), StatusCode::NOT_FOUND);
  }
}
