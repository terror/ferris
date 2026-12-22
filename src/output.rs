use super::*;

#[serde_as]
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Output {
  #[serde_as(as = "Base64")]
  pub(crate) data: Vec<u8>,
  pub(crate) stream: Stream,
}

impl Output {
  pub(crate) fn message(&self) -> Message {
    let mut frame = Vec::with_capacity(self.data.len() + 1);

    frame.push(self.stream as u8);
    frame.extend(&self.data);

    Message::Binary(frame.into())
  }
}
