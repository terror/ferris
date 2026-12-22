use super::*;

pub(crate) struct Docker {
  pub(crate) image: String,
  pub(crate) machine: Option<Machine>,
  pub(crate) runtime: Option<String>,
  pub(crate) time_limit: Duration,
}

impl Docker {
  const ARGUMENTS: &[&str] = &[
    "run",
    "--cap-drop=ALL",
    "--cpus=2",
    "--interactive",
    "--log-driver=none",
    "--memory=1g",
    "--memory-swap=1g",
    "--network=none",
    "--pids-limit=256",
    "--pull=never",
    "--read-only",
    "--rm",
    "--security-opt=no-new-privileges",
    "--tmpfs=/tmp:exec,mode=1777,nodev,nosuid,size=256m",
    "--ulimit=core=0",
  ];

  const GRACE: Duration = Duration::from_secs(5);

  async fn command(&self) -> Result<Command> {
    match &self.machine {
      Some(machine) => machine.command().await,
      None => Ok(Command::new("docker")),
    }
  }

  pub(crate) async fn kill(&self, name: &str) -> Result {
    self
      .command()
      .await?
      .args(["kill", name])
      .output()
      .await
      .context(error::DockerSpawn)?;

    Ok(())
  }

  async fn run(self: &Arc<Self>) -> Result<Container> {
    let name = format!(
      "ferris-{}",
      Alphanumeric.sample_string(&mut rand::rng(), 16),
    );

    let mut command = self.command().await?;

    command.args(Self::ARGUMENTS).args(["--name", &name]);

    if let Some(runtime) = &self.runtime {
      command.args(["--runtime", runtime]);
    }

    let child = command
      .arg(&self.image)
      .arg((self.time_limit + Self::GRACE).as_secs().to_string())
      .stderr(Stdio::piped())
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .spawn()
      .context(error::DockerSpawn)?;

    Container::new(child, self.clone(), name).await
  }

  pub(crate) async fn start(self: &Arc<Self>) -> Result<Container> {
    let result = self.run().await;

    if let Err(error) = &result
      && let Some(machine) = &self.machine
    {
      tracing::warn!("{}", error.chain());

      machine.forget().await;

      return self.run().await;
    }

    result
  }
}
