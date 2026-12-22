use super::*;

#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub(crate) enum ClientMessage {
  Eof,
  Run { code: String, task: Task },
  Stdin { data: String },
}
