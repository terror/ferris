use super::*;

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub(crate) struct Snippet {
  pub(crate) code: String,
  pub(crate) execution: Option<Execution>,
}

impl Snippet {
  pub(crate) fn size(&self) -> usize {
    self.code.len()
      + self.execution.as_ref().map_or(0, |execution| {
        execution
          .output
          .iter()
          .map(|output| output.data.len())
          .sum::<usize>()
      })
  }
}
