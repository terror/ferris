use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct Instance {
  pub(crate) id: String,
  pub(crate) name: Option<String>,
  pub(crate) status: InstanceStatus,
}
