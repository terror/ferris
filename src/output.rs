use super::*;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Output {
  data: String,
  stream: Stream,
}
