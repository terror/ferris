use super::*;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Stream {
  Diagnostic,
  Stderr,
  Stdin,
  Stdout,
}
