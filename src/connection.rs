use super::*;

pub(crate) struct Connection {
  client: Arc<Client>,
  executions: Arc<Executions>,
  pending: VecDeque<ClientMessage>,
  sandbox: Arc<Sandbox>,
  socket: WebSocket,
}

impl Connection {
  const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

  const NOTICE_DELAY: Duration = Duration::from_millis(100);

  const PENDING_LIMIT: usize = 16;

  const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

  async fn execute(
    &mut self,
    code: String,
    task: Task,
  ) -> Result<Option<Completion>> {
    let rejected = |outcome| {
      Ok(Some(Completion {
        execution: None,
        outcome,
      }))
    };

    let client = self.client.clone();

    let Some(_connection) =
      client.connect().filter(|_connection| client.charge())
    else {
      return rejected(Outcome::RateLimited);
    };

    let sandbox = self.sandbox.clone();

    if sandbox.is_exhausted()? {
      return rejected(Outcome::Exhausted);
    }

    let permits = async {
      let permit = client.permit().await;

      sandbox.permit().await.map(|permits| (permit, permits))
    };

    let Some(permits) = self.wait(permits, r#"{"kind":"waiting"}"#).await
    else {
      return Ok(None);
    };

    let Some(_permits) = permits else {
      return rejected(Outcome::Busy);
    };

    let Some(container) = self
      .wait(sandbox.container(), r#"{"kind":"starting"}"#)
      .await
    else {
      return Ok(None);
    };

    let mut container = container?;

    self.notify(r#"{"kind":"started"}"#).await;

    let mut recorder = Recorder::new(task);

    let result = timeout(
      sandbox.time_limit(),
      self.relay(&code, &mut container, &mut recorder, task),
    )
    .await
    .unwrap_or(Ok(Some(Outcome::Timeout)));

    container.kill().await;

    Ok(result?.map(|outcome| Completion {
      execution: (task != Task::Format).then(|| {
        self.executions.insert(Snippet {
          code,
          execution: Some(recorder.finish(outcome)),
        })
      }),
      outcome,
    }))
  }

  pub(crate) fn new(
    client: Arc<Client>,
    executions: Arc<Executions>,
    sandbox: Arc<Sandbox>,
    socket: WebSocket,
  ) -> Self {
    Self {
      client,
      executions,
      pending: VecDeque::new(),
      sandbox,
      socket,
    }
  }

  async fn next(&mut self) -> Option<ClientMessage> {
    match self.pending.pop_front() {
      Some(message) => Some(message),
      None => self.receive().await,
    }
  }

  async fn notify(&mut self, message: &'static str) {
    self.socket.send(Message::Text(message.into())).await.ok();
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
    code: &str,
    container: &mut Container,
    recorder: &mut Recorder,
    task: Task,
  ) -> Result<Option<Outcome>> {
    container
      .write(format!("{}\n{}\n{code}", <&str>::from(task), code.len()).into());

    loop {
      select! {
        event = container.read() => {
          let Some(event) = event? else {
            let code = container.wait().await?;

            return Ok(Some(Outcome::Exit { code }));
          };

          let message = match event {
            Event::Compiled => {
              recorder.compiled();
              Message::Text(r#"{"kind":"compiled"}"#.into())
            }
            Event::Output(output) => {
              let message = output.message();

              if !recorder.record(output) {
                return Ok(Some(Outcome::OutputLimit));
              }

              message
            }
          };

          if self.socket.send(message).await.is_err() {
            return Ok(None);
          }
        }
        message = self.next() => match message {
          Some(ClientMessage::Eof) => container.close_stdin(),
          Some(ClientMessage::Stdin { data }) => {
            let data = data.into_bytes();

            if !container.write(data.clone()) {
              return Ok(None);
            }

            if !recorder.record(Output { data, stream: Stream::Stdin }) {
              return Ok(Some(Outcome::OutputLimit));
            }
          }
          Some(ClientMessage::Run { .. }) | None => return Ok(None),
        }
      }
    }
  }

  pub(crate) async fn run(mut self) {
    let Ok(Some(ClientMessage::Run { code, task })) =
      timeout(Self::REQUEST_TIMEOUT, self.receive()).await
    else {
      return;
    };

    let start = Instant::now();

    let completion = self.execute(code, task).await.unwrap_or_else(|error| {
      tracing::error!("{}", error.chain());

      Some(Completion {
        execution: None,
        outcome: Outcome::Error,
      })
    });

    tracing::info!(
      outcome = ?completion.as_ref().map(|completion| completion.outcome),
      seconds = start.elapsed().as_secs_f32(),
      task = <&str>::from(task),
      "run finished",
    );

    if let Some(completion) = completion {
      let message = serde_json::to_string(&completion).unwrap();

      timeout(Self::CLOSE_TIMEOUT, async {
        self.socket.send(Message::Text(message.into())).await.ok();

        while let Some(Ok(_)) = self.socket.recv().await {}
      })
      .await
      .ok();
    }
  }

  async fn wait<T>(
    &mut self,
    future: impl Future<Output = T>,
    notice: &'static str,
  ) -> Option<T> {
    let mut future = pin!(future);

    if let Ok(output) = timeout(Self::NOTICE_DELAY, &mut future).await {
      return Some(output);
    }

    self.notify(notice).await;

    loop {
      select! {
        output = &mut future => return Some(output),
        message = self.receive() => {
          let message = message?;

          if self.pending.len() == Self::PENDING_LIMIT {
            return None;
          }

          self.pending.push_back(message);
        }
      }
    }
  }
}
