use super::*;

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub(crate) struct CheckResponse {
  #[cfg_attr(test, ts(type = "CompilerDiagnostic[]"))]
  pub(crate) diagnostics: Vec<Box<RawValue>>,
}
