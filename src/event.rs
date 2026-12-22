use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum Event {
  Compiled,
  Output(Output),
}
