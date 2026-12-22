use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum Event {
  Compiled,
  Diagnostic(Vec<u8>),
  Stderr(Vec<u8>),
  Stdout(Vec<u8>),
}

impl Event {
  fn frame(stream: u8, data: &[u8]) -> Message {
    let mut frame = Vec::with_capacity(data.len() + 1);

    frame.push(stream);
    frame.extend(data);

    Message::Binary(frame.into())
  }

  pub(crate) fn len(&self) -> usize {
    match self {
      Self::Compiled => 0,
      Self::Diagnostic(data) | Self::Stderr(data) | Self::Stdout(data) => {
        data.len()
      }
    }
  }

  pub(crate) fn message(&self) -> Message {
    match self {
      Self::Compiled => Message::Text(r#"{"kind":"compiled"}"#.into()),
      Self::Diagnostic(data) => Self::frame(2, data),
      Self::Stderr(data) => Self::frame(1, data),
      Self::Stdout(data) => Self::frame(0, data),
    }
  }
}
