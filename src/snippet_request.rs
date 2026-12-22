use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct SnippetRequest {
  pub(crate) code: String,
  pub(crate) execution: Option<String>,
}
