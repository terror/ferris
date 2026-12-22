use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Stream {
  Diagnostic = 2,
  Stderr = 1,
  Stdin = 3,
  Stdout = 0,
}
