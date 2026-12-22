use super::*;

pub(crate) enum RunState {
  Disconnected,
  Finished(Completion),
  Queued {
    permits: Vec<OwnedSemaphorePermit>,
  },
  Running {
    container: Container,
    permits: Vec<OwnedSemaphorePermit>,
  },
  Starting {
    permits: Vec<OwnedSemaphorePermit>,
  },
}

impl From<Outcome> for RunState {
  fn from(outcome: Outcome) -> Self {
    Self::Finished(outcome.into())
  }
}
