use super::*;

#[derive(Clone, Copy, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub(crate) enum Outcome {
  Busy,
  Error,
  Exhausted,
  Exit { code: i32 },
  OutputLimit,
  RateLimited,
  Timeout,
}
