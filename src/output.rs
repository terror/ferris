use super::*;

#[serde_as]
#[derive(Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(TS))]
pub(crate) struct Output {
  #[cfg_attr(test, ts(type = "string"))]
  #[serde_as(as = "Base64")]
  pub(crate) data: Vec<u8>,
  pub(crate) stream: Stream,
}

impl From<&Output> for Message {
  fn from(Output { data, stream }: &Output) -> Self {
    let mut frame = Vec::with_capacity(data.len() + 1);

    frame.push(*stream as u8);
    frame.extend(data);

    Self::Binary(frame.into())
  }
}
