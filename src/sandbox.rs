use super::*;

pub(crate) struct Sandbox {
  containers: Mutex<VecDeque<Container>>,
  docker: Arc<Docker>,
  is_healthy: AtomicBool,
  notify: Notify,
  permits: Semaphore,
  queue: Semaphore,
  used: Mutex<Instant>,
  warm_limit: NonZeroUsize,
}

impl Sandbox {
  const INTERVAL: Duration = Duration::from_secs(1);

  const RETRY_INTERVAL: Duration = Duration::from_secs(10);

  pub(crate) async fn container(&self) -> Result<Container> {
    *self.used.lock().unwrap() = Instant::now();

    let warm = {
      let mut containers = self.containers.lock().unwrap();

      iter::from_fn(|| containers.pop_front())
        .find_map(|mut container| container.is_running().then_some(container))
    };

    let container = match warm {
      Some(container) => Ok(container),
      None => self.start().await,
    };

    self.notify.notify_one();

    container
  }

  pub(crate) fn is_exhausted(&self) -> Result<bool> {
    self.docker.host.is_exhausted().context(error::MachineUsage)
  }

  pub(crate) fn is_healthy(&self) -> bool {
    self.is_healthy.load(atomic::Ordering::Relaxed)
  }

  async fn maintain(self: Arc<Self>) {
    loop {
      let interval = if self.docker.host.is_idle(self.unused()) {
        self.containers.lock().unwrap().clear();
        Self::INTERVAL
      } else if self.warm_count() < self.warm_limit.get() {
        match self.start().await {
          Ok(container) => {
            self.containers.lock().unwrap().push_back(container);
            continue;
          }
          Err(error) => {
            tracing::error!("{}", error.chain());
            Self::RETRY_INTERVAL
          }
        }
      } else {
        Self::INTERVAL
      };

      timeout(interval, self.notify.notified()).await.ok();
    }
  }

  async fn meter(self: Arc<Self>) {
    loop {
      sleep(Usage::INTERVAL).await;

      if let Err(error) = self.docker.host.record(self.unused()) {
        tracing::error!("{}", error.chain());
      }
    }
  }

  pub(crate) fn new(
    docker: Docker,
    queue_limit: usize,
    run_limit: usize,
    warm_limit: NonZeroUsize,
  ) -> Arc<Self> {
    let sandbox = Arc::new(Self {
      containers: Mutex::new(VecDeque::new()),
      docker: Arc::new(docker),
      is_healthy: AtomicBool::new(true),
      notify: Notify::new(),
      permits: Semaphore::new(run_limit),
      queue: Semaphore::new(run_limit + queue_limit),
      used: Mutex::new(Instant::now()),
      warm_limit,
    });

    tokio::spawn(sandbox.clone().maintain());

    tokio::spawn(sandbox.clone().meter());

    sandbox
  }

  pub(crate) async fn permit(
    &self,
  ) -> Option<(SemaphorePermit<'_>, SemaphorePermit<'_>)> {
    let place = self.queue.try_acquire().ok()?;

    Some((place, self.permits.acquire().await.unwrap()))
  }

  async fn start(&self) -> Result<Container> {
    let result = self.docker.start().await;

    self
      .is_healthy
      .store(result.is_ok(), atomic::Ordering::Relaxed);

    result
  }

  pub(crate) fn time_limit(&self) -> Duration {
    self.docker.time_limit
  }

  fn unused(&self) -> Duration {
    self.used.lock().unwrap().elapsed()
  }

  fn warm_count(&self) -> usize {
    let mut containers = self.containers.lock().unwrap();

    containers.retain_mut(Container::is_running);

    containers.len()
  }
}
