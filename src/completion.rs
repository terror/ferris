use super::*;

#[derive(Debug, Serialize)]
pub(crate) struct Completion {
  pub(crate) execution: Option<String>,
  #[serde(flatten)]
  pub(crate) outcome: Outcome,
}
