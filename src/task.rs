use super::*;

#[derive(
  Clone, Copy, Debug, Deserialize, IntoStaticStr, PartialEq, Serialize,
)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub(crate) enum Task {
  Assembly,
  Clippy,
  Expand,
  Format,
  Miri,
  Run,
  Test,
}
