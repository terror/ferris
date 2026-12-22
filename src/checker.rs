use super::*;

pub(crate) struct Checker {
  client: Arc<Client>,
  sandbox: Arc<Sandbox>,
  socket: WebSocket,
}

impl Checker {
  const CHECKED: &[u8] = b"checked\n";

  const IDLE_LIMIT: Duration = Duration::from_mins(1);

  const OUTPUT_LIMIT: usize = 1024 * 1024;

  const TIME_LIMIT: Duration = Duration::from_secs(15);

  async fn check(
    code: &str,
    container: &mut Container,
  ) -> Result<Option<CheckResponse>> {
    if !container.write(format!("{}\n{code}", code.len()).into()) {
      return Ok(None);
    }

    let mut output = Vec::new();

    while !output.ends_with(Self::CHECKED) {
      match container.read().await? {
        None => return Ok(None),
        Some(Event::Compiled) => {}
        Some(Event::Output(Output { data, stream })) => match stream {
          Stream::Diagnostic | Stream::Stderr | Stream::Stdin => {}
          Stream::Stdout => output.extend(data),
        },
      }

      if output.len() > Self::OUTPUT_LIMIT {
        return Ok(None);
      }
    }

    Ok(Some(CheckResponse {
      diagnostics: output
        .split(|byte| *byte == b'\n')
        .filter_map(|line| serde_json::from_slice(line).ok())
        .collect(),
    }))
  }

  pub(crate) fn new(
    client: Arc<Client>,
    sandbox: Arc<Sandbox>,
    socket: WebSocket,
  ) -> Self {
    Self {
      client,
      sandbox,
      socket,
    }
  }

  async fn receive(&mut self) -> Option<CheckRequest> {
    loop {
      match self.socket.recv().await?.ok()? {
        Message::Binary(_) | Message::Close(_) => return None,
        Message::Ping(_) | Message::Pong(_) => {}
        Message::Text(text) => return serde_json::from_str(&text).ok(),
      }
    }
  }

  async fn relay(&mut self, container: &mut Container) -> Result {
    container.write("check\n".into());

    while let Ok(Some(CheckRequest { code })) =
      timeout(Self::IDLE_LIMIT, self.receive()).await
    {
      self.sandbox.touch();

      let Ok(response) =
        timeout(Self::TIME_LIMIT, Self::check(&code, container)).await
      else {
        break;
      };

      let Some(response) = response? else {
        break;
      };

      let response = serde_json::to_string(&response).unwrap();

      if self
        .socket
        .send(Message::Text(response.into()))
        .await
        .is_err()
      {
        break;
      }
    }

    Ok(())
  }

  pub(crate) async fn run(mut self) {
    if let Err(error) = self.serve().await {
      tracing::error!("{}", error.chain());
    }
  }

  async fn serve(&mut self) -> Result {
    let Some(_permits) =
      self.client.check_permit().zip(self.sandbox.check_permit())
    else {
      return Ok(());
    };

    if self.sandbox.is_exhausted()? {
      return Ok(());
    }

    let mut container = self.sandbox.container().await?;

    let result = self.relay(&mut container).await;

    container.kill().await;

    result
  }
}
