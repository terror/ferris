use super::*;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Snippet {
  code: String,
  execution: Option<Execution>,
}
