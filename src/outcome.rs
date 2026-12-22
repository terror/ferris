use super::*;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub(crate) enum Outcome {
  Busy,
  Error,
  Exit { code: i32 },
  OutputLimit,
  Timeout,
}
