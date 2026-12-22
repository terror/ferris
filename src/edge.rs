use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct Edge {
  pub(crate) node: Instance,
}
