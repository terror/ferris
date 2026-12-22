use super::*;

pub(crate) struct Machine {
  environment: String,
  id: tokio::sync::Mutex<Option<String>>,
  image: String,
  project: String,
  usage: Usage,
}

impl Machine {
  const CREATE: &str = "mutation($input: SandboxCreateInput!) { \
    sandboxCreate(input: $input) { id } }";

  const DESTROY: &str = "mutation($environment: String!, $id: String!) { \
    sandboxDestroy(environmentId: $environment, id: $id) { id } }";

  const FIND: &str = "query($environment: String!) { \
    sandboxes(environmentId: $environment, active: true) { \
    edges { node { id name status } } } }";

  pub(crate) const IDLE_LIMIT: Duration = Duration::from_mins(5);

  const LIMIT: Duration = Duration::from_mins(5);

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

  async fn api(&self, query: &str, variables: Value) -> Result<Value> {
    let output = Self::output(
      Command::new("railway")
        .args(["api", query, "--compact", "--variables"])
        .arg(variables.to_string()),
    )
    .await?;

    serde_json::from_slice(&output).context(error::RailwayResponse)
  }

  pub(crate) async fn command(&self) -> Result<Command> {
    let mut command = self.exec(&self.id().await?);

    command.args(["timeout", Self::SESSION_LIMIT, "docker"]);

    Ok(command)
  }

  fn exec(&self, id: &str) -> Command {
    let mut command = Command::new("railway");

    command
      .args(["sandbox", "exec", "--environment", &self.environment])
      .args(["--id", id, "--project", &self.project, "--"]);

    command
  }

  async fn find(&self) -> Result<Option<(String, String)>> {
    let response = self
      .api(Self::FIND, json!({ "environment": self.environment }))
      .await?;

    Ok(
      response["data"]["sandboxes"]["edges"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|edge| &edge["node"])
        .find(|node| node["name"] == Self::NAME)
        .and_then(|node| {
          Some((node["id"].as_str()?.into(), node["status"].as_str()?.into()))
        }),
    )
  }

  async fn id(&self) -> Result<String> {
    let mut id = self.id.lock().await;

    if let Some(id) = &*id {
      return Ok(id.clone());
    }

    let resolved = self.resolve().await?;

    self.prepare(&resolved).await?;

    *id = Some(resolved.clone());

    Ok(resolved)
  }

  pub(crate) fn is_exhausted(&self) -> ServerResult<bool> {
    self.usage.is_exhausted()
  }

  pub(crate) fn new(
    environment: String,
    image: String,
    project: String,
    usage: Usage,
  ) -> Self {
    Self {
      environment,
      id: tokio::sync::Mutex::new(None),
      image,
      project,
      usage,
    }
  }

  async fn output(command: &mut Command) -> Result<Vec<u8>> {
    let output = timeout(Self::LIMIT, command.kill_on_drop(true).output())
      .await
      .ok()
      .context(error::RailwayTimeout)?
      .context(error::RailwaySpawn)?;

    ensure! {
      output.status.success(),
      error::Railway {
        message: output.stderr.trim_ascii().escape_ascii().to_string(),
      },
    }

    Ok(output.stdout)
  }

  async fn prepare(&self, id: &str) -> Result {
    let script = format!("image='{}'\n{}", self.image, Self::PREPARE);

    Self::output(self.exec(id).arg(script)).await?;

    Ok(())
  }

  pub(crate) fn record(&self, unused: Duration) -> ServerResult {
    if unused < Self::IDLE_LIMIT + Self::SLEEP_LIMIT {
      self.usage.record()?;
    }

    Ok(())
  }

  pub(crate) async fn reset(&self) {
    *self.id.lock().await = None;
  }

  async fn resolve(&self) -> Result<String> {
    for _ in 0..Self::POLL_LIMIT {
      match self.find().await? {
        None => {
          self
            .api(
              Self::CREATE,
              json!({
                "input": {
                  "destroyAfterIdleMinutes": 0,
                  "environmentId": self.environment,
                  "name": Self::NAME,
                  "resources": { "cpu": 2, "memoryGB": 2 },
                  "sleepAfterIdleMinutes": Self::SLEEP_LIMIT.as_secs() / 60,
                },
              }),
            )
            .await?;
        }
        Some((id, status)) => match status.as_str() {
          "FAILED" => {
            self
              .api(
                Self::DESTROY,
                json!({ "environment": self.environment, "id": id }),
              )
              .await?;
          }
          "RUNNING" | "SLEEPING" => return Ok(id),
          _ => {}
        },
      }

      sleep(Self::POLL_INTERVAL).await;
    }

    Err(error::MachineStart.build())
  }
}
