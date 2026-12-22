use super::*;

pub(crate) enum Host {
  Local,
  Railway(Machine),
}

impl Host {
  pub(crate) async fn command(&self) -> Result<Command> {
    match self {
      Self::Local => Ok(Command::new("docker")),
      Self::Railway(machine) => machine.command().await,
    }
  }

  pub(crate) fn is_exhausted(&self) -> ServerResult<bool> {
    match self {
      Self::Local => Ok(false),
      Self::Railway(machine) => machine.is_exhausted(),
    }
  }

  pub(crate) fn is_idle(&self, unused: Duration) -> bool {
    match self {
      Self::Local => false,
      Self::Railway(_machine) => unused >= Machine::IDLE_LIMIT,
    }
  }

  pub(crate) fn record(&self, unused: Duration) -> ServerResult {
    match self {
      Self::Local => Ok(()),
      Self::Railway(machine) => machine.record(unused),
    }
  }

  pub(crate) async fn recover(&self) -> bool {
    match self {
      Self::Local => false,
      Self::Railway(machine) => {
        machine.reset().await;
        true
      }
    }
  }
}
