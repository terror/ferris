use super::*;

pub(crate) struct Connection {
  sandbox: Arc<Sandbox>,
  socket: WebSocket,
}

impl Connection {
  const OUTPUT_LIMIT: usize = 1024 * 1024;

  const SEND_TIMEOUT: Duration = Duration::from_secs(5);

  async fn execute(
    &mut self,
    code: String,
    task: Task,
  ) -> Result<Option<Outcome>> {
    let sandbox = self.sandbox.clone();

    let Some(_permit) = sandbox.permit() else {
      return Ok(Some(Outcome::Busy));
    };

    let mut container = sandbox.container().await?;

    let result =
      timeout(sandbox.time_limit(), self.relay(code, &mut container, task))
        .await
        .unwrap_or(Ok(Some(Outcome::Timeout)));

    container.kill().await;

    result
  }

  pub(crate) fn new(sandbox: Arc<Sandbox>, socket: WebSocket) -> Self {
    Self { sandbox, socket }
  }

  async fn receive(&mut self) -> Option<ClientMessage> {
    loop {
      match self.socket.recv().await?.ok()? {
        Message::Binary(_) | Message::Close(_) => return None,
        Message::Ping(_) | Message::Pong(_) => {}
        Message::Text(text) => return serde_json::from_str(&text).ok(),
      }
    }
  }

  async fn relay(
    &mut self,
    code: String,
    container: &mut Container,
    task: Task,
  ) -> Result<Option<Outcome>> {
    container
      .write(format!("{}\n{}\n{code}", <&str>::from(task), code.len()).into());

    let mut output = 0;

    loop {
      select! {
        event = container.read() => {
          let Some(event) = event? else {
            let code = container.wait().await?;

            return Ok(Some(Outcome::Exit { code }));
          };

          output += event.len();

          if output > Self::OUTPUT_LIMIT {
            return Ok(Some(Outcome::OutputLimit));
          }

          if self.socket.send(event.message()).await.is_err() {
            return Ok(None);
          }
        }
        message = self.receive() => match message {
          Some(ClientMessage::Eof) => container.close_stdin(),
          Some(ClientMessage::Stdin { data }) => {
            if !container.write(data.into()) {
              return Ok(None);
            }
          }
          Some(ClientMessage::Run { .. }) | None => return Ok(None),
        }
      }
    }
  }

  pub(crate) async fn run(mut self) {
    let Some(ClientMessage::Run { code, task }) = self.receive().await else {
      return;
    };

    let outcome = self.execute(code, task).await.unwrap_or_else(|error| {
      tracing::error!("{}", error.chain());
      Some(Outcome::Error)
    });

    if let Some(outcome) = outcome {
      let message = serde_json::to_string(&outcome).unwrap();

      timeout(
        Self::SEND_TIMEOUT,
        self.socket.send(Message::Text(message.into())),
      )
      .await
      .ok();
    }
  }
}
