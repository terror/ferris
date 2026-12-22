use super::*;

#[derive(Debug, Serialize)]
pub(crate) struct Execution {
  pub(crate) compiled: bool,
  pub(crate) duration: u64,
  pub(crate) outcome: Outcome,
  pub(crate) output: Vec<Output>,
  pub(crate) task: Task,
}
