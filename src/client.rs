use super::*;

pub(crate) struct Client {
  connections: Semaphore,
  runs: Semaphore,
  throttle: Mutex<Throttle>,
}

impl Client {
  const CONNECTION_LIMIT: usize = 4;

  const RUN_LIMIT: usize = 1;

  pub(crate) fn charge(&self) -> bool {
    self.throttle.lock().unwrap().charge(Instant::now())
  }

  pub(crate) fn connect(&self) -> Option<SemaphorePermit<'_>> {
    self.connections.try_acquire().ok()
  }

  pub(crate) fn is_idle(&self) -> bool {
    self.throttle.lock().unwrap().is_idle(Instant::now())
  }

  pub(crate) fn new() -> Self {
    Self {
      connections: Semaphore::new(Self::CONNECTION_LIMIT),
      runs: Semaphore::new(Self::RUN_LIMIT),
      throttle: Mutex::new(Throttle::new(Instant::now())),
    }
  }

  pub(crate) async fn permit(&self) -> SemaphorePermit<'_> {
    self.runs.acquire().await.unwrap()
  }
}
