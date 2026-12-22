use super::*;

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub(crate) enum ServerMessage {
  Compiled,
  Finished(Completion),
  Started,
  Starting,
  Waiting,
}

impl From<ServerMessage> for Message {
  fn from(message: ServerMessage) -> Self {
    Self::Text(serde_json::to_string(&message).unwrap().into())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn into_message() {
    #[track_caller]
    fn case(message: ServerMessage, expected: &str) {
      assert_eq!(Message::from(message), Message::Text(expected.into()));
    }

    case(ServerMessage::Compiled, r#"{"kind":"compiled"}"#);
    case(
      ServerMessage::Finished(Completion {
        execution: Some("foo".into()),
        outcome: Outcome::Exit { code: 1 },
      }),
      r#"{"kind":"finished","execution":"foo","outcome":{"kind":"exit","code":1}}"#,
    );
    case(
      ServerMessage::Finished(Outcome::OutputLimit.into()),
      r#"{"kind":"finished","execution":null,"outcome":{"kind":"output-limit"}}"#,
    );
  }
}
