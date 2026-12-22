use super::*;

pub(crate) struct Sandbox {
  docker: Arc<Docker>,
  permits: Semaphore,
  warm: Mutex<mpsc::Receiver<Option<Container>>>,
}

impl Sandbox {
  pub(crate) async fn container(&self) -> Result<Container> {
    let warm = self.warm.lock().unwrap().try_recv().ok().flatten();

    if let Some(mut container) = warm
      && container.is_running()
    {
      return Ok(container);
    }

    self.docker.start().await
  }

  pub(crate) fn new(
    docker: Docker,
    run_limit: usize,
    warm_limit: NonZeroUsize,
  ) -> Self {
    let docker = Arc::new(docker);

    let (sender, receiver) = mpsc::channel(warm_limit.get());

    tokio::spawn(Self::warm(docker.clone(), sender));

    Self {
      docker,
      permits: Semaphore::new(run_limit),
      warm: Mutex::new(receiver),
    }
  }

  pub(crate) fn permit(&self) -> Option<SemaphorePermit<'_>> {
    self.permits.try_acquire().ok()
  }

  pub(crate) fn time_limit(&self) -> Duration {
    self.docker.time_limit
  }

  async fn warm(docker: Arc<Docker>, sender: mpsc::Sender<Option<Container>>) {
    while let Ok(permit) = sender.reserve().await {
      permit.send(match docker.start().await {
        Ok(container) => Some(container),
        Err(error) => {
          tracing::error!("{}", error.chain());
          None
        }
      });
    }
  }
}
