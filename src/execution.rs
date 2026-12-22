use super::*;

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub(crate) struct Execution {
  pub(crate) compiled: bool,
  pub(crate) duration: u64,
  pub(crate) outcome: Outcome,
  pub(crate) output: Vec<Output>,
  pub(crate) task: Task,
}
