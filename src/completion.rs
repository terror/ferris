use super::*;

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub(crate) struct Completion {
  pub(crate) execution: Option<String>,
  pub(crate) outcome: Outcome,
}

impl From<Outcome> for Completion {
  fn from(outcome: Outcome) -> Self {
    Self {
      execution: None,
      outcome,
    }
  }
}
