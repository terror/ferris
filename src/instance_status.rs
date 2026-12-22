use super::*;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum InstanceStatus {
  Creating,
  Destroyed,
  Destroying,
  Failed,
  Running,
  Sleeping,
}
