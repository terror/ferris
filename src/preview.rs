use super::*;

#[derive(Deserialize)]
pub(crate) struct Preview {
  code: String,
}

impl Preview {
  const DESCRIPTION_LENGTH: usize = 300;

  const TITLE_LENGTH: usize = 80;

  fn description(&self) -> String {
    Self::escape(&self.code, Self::DESCRIPTION_LENGTH)
  }

  fn escape(text: &str, length: usize) -> String {
    let text = text.trim();

    let mut escaped = String::new();

    for character in text.chars().take(length) {
      match character {
        '"' => escaped.push_str("&quot;"),
        '&' => escaped.push_str("&amp;"),
        '<' => escaped.push_str("&lt;"),
        '>' => escaped.push_str("&gt;"),
        _ => escaped.push(character),
      }
    }

    if text.chars().nth(length).is_some() {
      escaped.push('…');
    }

    escaped
  }

  fn title(&self) -> String {
    let comment = self
      .code
      .lines()
      .next()
      .and_then(|line| line.trim().strip_prefix("//"))
      .map(|comment| comment.trim_start_matches(['!', '/']).trim())
      .filter(|comment| !comment.is_empty());

    match comment {
      Some(comment) => Self::escape(comment, Self::TITLE_LENGTH),
      None => "Rust snippet".into(),
    }
  }
}

impl Display for Preview {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let title = self.title();

    write!(f, "<title>{title} · ferris</title>")?;

    for (property, content) in [
      ("og:description", self.description()),
      ("og:site_name", "ferris".into()),
      ("og:title", title),
      ("og:type", "website".into()),
    ] {
      write!(f, r#"<meta property="{property}" content="{content}" />"#)?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn display() {
    #[track_caller]
    fn case(code: &str, title: &str, description: &str) {
      assert_eq!(
        Preview { code: code.into() }.to_string(),
        format!(
          "<title>{title} · ferris</title>\
          <meta property=\"og:description\" content=\"{description}\" />\
          <meta property=\"og:site_name\" content=\"ferris\" />\
          <meta property=\"og:title\" content=\"{title}\" />\
          <meta property=\"og:type\" content=\"website\" />",
        ),
      );
    }

    case("foo", "Rust snippet", "foo");
    case("//! <foo>\nbar", "&lt;foo&gt;", "//! &lt;foo&gt;\nbar");
    case("//\n\"&\"", "Rust snippet", "//\n&quot;&amp;&quot;");
    case(
      &"a".repeat(301),
      "Rust snippet",
      &format!("{}…", "a".repeat(300)),
    );
  }
}
