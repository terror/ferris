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

  fn admit(&self) -> Result<RunState> {
    let Some(connection) = self.client.connect() else {
      return Ok(Outcome::RateLimited.into());
    };

    if self.sandbox.is_exhausted()? {
      return Ok(Outcome::Exhausted.into());
    }

    Ok(RunState::Queued {
      permits: vec![connection],
    })
  }

  async fn execute(
    &mut self,
    code: &str,
    task: Task,
  ) -> Result<Option<Completion>> {
    let mut state = self.admit()?;

    loop {
      state = match state {
        RunState::Disconnected => return Ok(None),
        RunState::Finished(completion) => return Ok(Some(completion)),
        RunState::Queued { permits } => self.queue(permits).await,
        RunState::Running {
          container,
          permits: _permits,
        } => self.supervise(code, container, task).await?,
        RunState::Starting { permits } => self.start(permits).await?,
      };
    }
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

  async fn queue(
    &mut self,
    mut permits: Vec<OwnedSemaphorePermit>,
  ) -> RunState {
    let client = self.client.clone();

    let sandbox = self.sandbox.clone();

    let turn = async {
      permits.push(client.permit().await);
      permits.extend(sandbox.permits().await?);
      Some(permits)
    };

    match self.wait(turn, ServerMessage::Waiting).await {
      None => RunState::Disconnected,
      Some(None) => Outcome::Busy.into(),
      Some(Some(permits)) => RunState::Starting { permits },
    }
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
              ServerMessage::Compiled.into()
            }
            Event::Output(output) => {
              let message = Message::from(&output);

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

    let completion = self.execute(&code, task).await.unwrap_or_else(|error| {
      tracing::error!("{}", error.chain());

      Some(Outcome::Error.into())
    });

    tracing::info!(
      outcome = ?completion.as_ref().map(|completion| completion.outcome),
      seconds = start.elapsed().as_secs_f32(),
      task = <&str>::from(task),
      "run finished",
    );

    if let Some(completion) = completion {
      timeout(Self::CLOSE_TIMEOUT, async {
        self.send(ServerMessage::Finished(completion)).await;

        while let Some(Ok(_)) = self.socket.recv().await {}
      })
      .await
      .ok();
    }
  }

  async fn send(&mut self, message: ServerMessage) {
    self.socket.send(message.into()).await.ok();
  }

  async fn start(
    &mut self,
    permits: Vec<OwnedSemaphorePermit>,
  ) -> Result<RunState> {
    let sandbox = self.sandbox.clone();

    let Some(container) = self
      .wait(sandbox.container(), ServerMessage::Starting)
      .await
    else {
      return Ok(RunState::Disconnected);
    };

    Ok(RunState::Running {
      container: container?,
      permits,
    })
  }

  async fn supervise(
    &mut self,
    code: &str,
    mut container: Container,
    task: Task,
  ) -> Result<RunState> {
    self.send(ServerMessage::Started).await;

    let mut recorder = Recorder::new(task);

    let result = timeout(
      self.sandbox.time_limit(),
      self.relay(code, &mut container, &mut recorder, task),
    )
    .await
    .unwrap_or(Ok(Some(Outcome::Timeout)));

    container.kill().await;

    let Some(outcome) = result? else {
      return Ok(RunState::Disconnected);
    };

    let execution = (task != Task::Format).then(|| {
      self.executions.insert(Snippet {
        code: code.into(),
        execution: Some(recorder.finish(outcome)),
      })
    });

    Ok(RunState::Finished(Completion { execution, outcome }))
  }

  async fn wait<T>(
    &mut self,
    future: impl Future<Output = T>,
    notice: ServerMessage,
  ) -> Option<T> {
    let mut future = pin!(future);

    if let Ok(output) = timeout(Self::NOTICE_DELAY, &mut future).await {
      return Some(output);
    }

    self.send(notice).await;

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
