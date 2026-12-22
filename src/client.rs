use super::*;

pub(crate) struct Client {
  permits: Semaphore,
  throttle: Mutex<Throttle>,
}

impl Client {
  const RUN_LIMIT: usize = 2;

  pub(crate) fn charge(&self) -> bool {
    self.throttle.lock().unwrap().charge(Instant::now())
  }

  pub(crate) fn is_idle(&self) -> bool {
    self.throttle.lock().unwrap().is_idle(Instant::now())
  }

  pub(crate) fn new() -> Self {
    Self {
      permits: Semaphore::new(Self::RUN_LIMIT),
      throttle: Mutex::new(Throttle::new(Instant::now())),
    }
  }

  pub(crate) fn permit(&self) -> Option<SemaphorePermit<'_>> {
    self.permits.try_acquire().ok()
  }
}
