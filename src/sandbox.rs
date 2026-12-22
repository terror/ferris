use super::*;

pub(crate) struct Sandbox {
  checks: Arc<Semaphore>,
  containers: Mutex<VecDeque<Container>>,
  docker: Arc<Docker>,
  is_healthy: AtomicBool,
  notify: Notify,
  places: Arc<Semaphore>,
  runs: Arc<Semaphore>,
  used: Mutex<Instant>,
  warm_limit: NonZeroUsize,
}

impl Sandbox {
  const INTERVAL: Duration = Duration::from_secs(1);

  const RETRY_INTERVAL: Duration = Duration::from_secs(10);

  pub(crate) fn check_permit(&self) -> Option<OwnedSemaphorePermit> {
    self.checks.clone().try_acquire_owned().ok()
  }

  pub(crate) async fn container(&self) -> Result<Container> {
    self.touch();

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
    let mut state = self.survey();

    loop {
      state = match state {
        PoolState::Failing => {
          self.pause(Self::RETRY_INTERVAL).await;
          self.survey()
        }
        PoolState::Filling => match self.start().await {
          Ok(container) => {
            self.containers.lock().unwrap().push_back(container);
            self.survey()
          }
          Err(error) => {
            tracing::error!("{}", error.chain());
            PoolState::Failing
          }
        },
        PoolState::Full => {
          self.pause(Self::INTERVAL).await;
          self.survey()
        }
        PoolState::Idle => {
          self.containers.lock().unwrap().clear();
          self.pause(Self::INTERVAL).await;
          self.survey()
        }
      };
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
    check_limit: usize,
    docker: Docker,
    queue_limit: usize,
    run_limit: usize,
    warm_limit: NonZeroUsize,
  ) -> Arc<Self> {
    let sandbox = Arc::new(Self {
      checks: Arc::new(Semaphore::new(check_limit)),
      containers: Mutex::new(VecDeque::new()),
      docker: Arc::new(docker),
      is_healthy: AtomicBool::new(true),
      notify: Notify::new(),
      places: Arc::new(Semaphore::new(run_limit + queue_limit)),
      runs: Arc::new(Semaphore::new(run_limit)),
      used: Mutex::new(Instant::now()),
      warm_limit,
    });

    tokio::spawn(sandbox.clone().maintain());

    tokio::spawn(sandbox.clone().meter());

    sandbox
  }

  async fn pause(&self, interval: Duration) {
    timeout(interval, self.notify.notified()).await.ok();
  }

  pub(crate) async fn permits(&self) -> Option<[OwnedSemaphorePermit; 2]> {
    let place = self.places.clone().try_acquire_owned().ok()?;

    Some([place, self.runs.clone().acquire_owned().await.unwrap()])
  }

  async fn start(&self) -> Result<Container> {
    let result = self.docker.start().await;

    self
      .is_healthy
      .store(result.is_ok(), atomic::Ordering::Relaxed);

    result
  }

  fn survey(&self) -> PoolState {
    if self.docker.host.is_idle(self.unused()) {
      PoolState::Idle
    } else if self.warm_count() < self.warm_limit.get() {
      PoolState::Filling
    } else {
      PoolState::Full
    }
  }

  pub(crate) fn time_limit(&self) -> Duration {
    self.docker.time_limit
  }

  pub(crate) fn touch(&self) {
    *self.used.lock().unwrap() = Instant::now();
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
