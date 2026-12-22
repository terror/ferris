use super::*;

pub(crate) struct Railway {
  pub(crate) environment: String,
  pub(crate) project: String,
}

impl Railway {
  const CREATE: &str = "mutation($input: SandboxCreateInput!) { \
    sandboxCreate(input: $input) { id name status } }";

  const DESTROY: &str = "mutation($environment: String!, $id: String!) { \
    sandboxDestroy(environmentId: $environment, id: $id) { id } }";

  const FIND: &str = "query($environment: String!) { \
    sandboxes(environmentId: $environment, active: true) { \
    edges { node { id name status } } } }";

  async fn api<T: DeserializeOwned>(
    query: &str,
    pointer: &str,
    variables: Value,
  ) -> Result<T> {
    let output = Command::new("railway")
      .args(["api", query, "--compact", "--variables"])
      .arg(variables.to_string())
      .run(b"")
      .await?;

    let mut response = serde_json::from_slice::<Value>(&output)
      .context(error::RailwayResponse)?;

    serde_json::from_value(
      response.pointer_mut(pointer).map_or_default(Value::take),
    )
    .context(error::RailwayResponse)
  }

  pub(crate) async fn create(
    &self,
    name: &str,
    sleep_limit: Duration,
  ) -> Result<Instance> {
    Self::api(
      Self::CREATE,
      "/data/sandboxCreate",
      json!({
        "input": {
          "destroyAfterIdleMinutes": 0,
          "environmentId": self.environment,
          "name": name,
          "resources": { "cpu": 2, "memoryGB": 2 },
          "sleepAfterIdleMinutes": sleep_limit.as_secs() / 60,
        },
      }),
    )
    .await
  }

  pub(crate) async fn destroy(&self, id: &str) -> Result {
    Self::api::<IgnoredAny>(
      Self::DESTROY,
      "/data/sandboxDestroy",
      json!({ "environment": self.environment, "id": id }),
    )
    .await?;

    Ok(())
  }

  pub(crate) fn exec(&self, id: &str) -> Command {
    let mut command = Command::new("railway");

    command
      .args(["sandbox", "exec", "--environment", &self.environment])
      .args(["--id", id, "--project", &self.project, "--"]);

    command
  }

  pub(crate) async fn find(&self, name: &str) -> Result<Option<Instance>> {
    Ok(
      Self::api::<Vec<Edge>>(
        Self::FIND,
        "/data/sandboxes/edges",
        json!({ "environment": self.environment }),
      )
      .await?
      .into_iter()
      .map(|edge| edge.node)
      .find(|instance| instance.name.as_deref() == Some(name)),
    )
  }
}
