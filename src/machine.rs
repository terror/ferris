use super::*;

pub(crate) struct Machine {
  image: String,
  railway: Railway,
  state: tokio::sync::Mutex<MachineState>,
  usage: Usage,
}

impl Machine {
  pub(crate) const IDLE_LIMIT: Duration = Duration::from_mins(5);

  const NAME: &str = "ferris";

  const POLL_INTERVAL: Duration = Duration::from_secs(1);

  const POLL_LIMIT: usize = 60;

  const PREPARE: &str = r#"
    set -e

    if ! docker image inspect "$image" > /dev/null 2>&1; then
      docker pull --quiet "$image"

      docker image ls --format '{{.Repository}}:{{.Tag}}' \
        | grep --fixed-strings --invert-match --line-regexp "$image" \
        | xargs --no-run-if-empty docker image rm \
        || true
    fi
  "#;

  const SESSION_LIMIT: &str = "3600";

  const SLEEP_LIMIT: Duration = Duration::from_mins(1);

  pub(crate) async fn command(&self) -> Result<Command> {
    let mut command = self.railway.exec(&self.id().await?);

    command.args(["timeout", Self::SESSION_LIMIT, "docker"]);

    Ok(command)
  }

  async fn id(&self) -> Result<String> {
    let mut state = self.state.lock().await;

    match &*state {
      MachineState::Ready { id } => Ok(id.clone()),
      MachineState::Unresolved => {
        let id = self.resolve().await?;

        self.prepare(&id).await?;

        *state = MachineState::Ready { id: id.clone() };

        Ok(id)
      }
    }
  }

  pub(crate) fn is_exhausted(&self) -> ServerResult<bool> {
    self.usage.is_exhausted()
  }

  pub(crate) fn new(image: String, railway: Railway, usage: Usage) -> Self {
    Self {
      image,
      railway,
      state: tokio::sync::Mutex::new(MachineState::Unresolved),
      usage,
    }
  }

  async fn poll(&self) -> Result<Option<Instance>> {
    sleep(Self::POLL_INTERVAL).await;

    self.railway.find(Self::NAME).await
  }

  async fn prepare(&self, id: &str) -> Result {
    let script = format!("image='{}'\n{}", self.image, Self::PREPARE);

    self.railway.exec(id).arg(script).run(b"").await?;

    Ok(())
  }

  pub(crate) fn record(&self, unused: Duration) -> ServerResult {
    if unused < Self::IDLE_LIMIT + Self::SLEEP_LIMIT {
      self.usage.record()?;
    }

    Ok(())
  }

  pub(crate) async fn reset(&self) {
    *self.state.lock().await = MachineState::Unresolved;
  }

  async fn resolve(&self) -> Result<String> {
    let mut instance = self.railway.find(Self::NAME).await?;

    for _ in 0..Self::POLL_LIMIT {
      instance = match instance {
        None => Some(self.railway.create(Self::NAME, Self::SLEEP_LIMIT).await?),
        Some(instance) => match instance.status {
          InstanceStatus::Creating => self.poll().await?.or(Some(instance)),
          InstanceStatus::Destroyed | InstanceStatus::Destroying => {
            self.poll().await?
          }
          InstanceStatus::Failed => {
            self.railway.destroy(&instance.id).await?;
            self.poll().await?
          }
          InstanceStatus::Running | InstanceStatus::Sleeping => {
            return Ok(instance.id);
          }
        },
      };
    }

    Err(error::MachineStart.build())
  }
}
