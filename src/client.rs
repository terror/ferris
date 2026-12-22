use super::*;

pub(crate) struct Client {
  checks: Arc<Semaphore>,
  connections: Arc<Semaphore>,
  runs: Arc<Semaphore>,
  throttle: Mutex<Throttle>,
}

impl Client {
  const CHECK_LIMIT: usize = 2;

  const CONNECTION_LIMIT: usize = 4;

  const RUN_LIMIT: usize = 1;

  pub(crate) fn charge(&self) -> bool {
    self.throttle.lock().unwrap().charge(Instant::now())
  }

  pub(crate) fn check_permit(&self) -> Option<OwnedSemaphorePermit> {
    self.checks.clone().try_acquire_owned().ok()
  }

  pub(crate) fn connect(&self) -> Option<OwnedSemaphorePermit> {
    let permit = self.connections.clone().try_acquire_owned().ok()?;

    self.charge().then_some(permit)
  }

  pub(crate) fn is_idle(&self) -> bool {
    self.throttle.lock().unwrap().is_idle(Instant::now())
  }

  pub(crate) fn new() -> Self {
    Self {
      checks: Arc::new(Semaphore::new(Self::CHECK_LIMIT)),
      connections: Arc::new(Semaphore::new(Self::CONNECTION_LIMIT)),
      runs: Arc::new(Semaphore::new(Self::RUN_LIMIT)),
      throttle: Mutex::new(Throttle::new(Instant::now())),
    }
  }

  pub(crate) async fn permit(&self) -> OwnedSemaphorePermit {
    self.runs.clone().acquire_owned().await.unwrap()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn connection_limit() {
    let client = Client::new();

    let connections = iter::from_fn(|| client.connect()).collect::<Vec<_>>();

    assert_eq!(connections.len(), Client::CONNECTION_LIMIT);

    drop(connections);

    assert!(client.connect().is_some());
  }
}
