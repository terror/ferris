use super::*;

#[derive(Deserialize, Serialize)]
pub(crate) struct Entry {
  pub(crate) id: String,
  pub(crate) snippet: Box<RawValue>,
}
