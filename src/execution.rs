use super::*;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Execution {
  compiled: bool,
  duration: f64,
  outcome: Outcome,
  output: Vec<Output>,
  task: Task,
}
