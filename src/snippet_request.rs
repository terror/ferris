use super::*;

#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub(crate) struct SnippetRequest {
  pub(crate) code: String,
  pub(crate) execution: Option<String>,
}
