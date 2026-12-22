use super::*;

#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub(crate) struct CheckRequest {
  pub(crate) code: String,
}
