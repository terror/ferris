use super::*;

pub(crate) struct Container {
  child: Child,
  docker: Arc<Docker>,
  events: VecDeque<Event>,
  name: String,
  parser: StderrParser,
  stderr: Option<ChildStderr>,
  stdin: Option<mpsc::Sender<Vec<u8>>>,
  stdout: Option<ChildStdout>,
}

impl Container {
  const READY: &[u8] = b"ready\n";

  const READ_SIZE: usize = 8 * 1024;

  const START_TIMEOUT: Duration = Duration::from_mins(1);

  const STDIN_CAPACITY: usize = 256;

  pub(crate) fn close_stdin(&mut self) {
    self.stdin = None;
  }

  pub(crate) fn is_running(&mut self) -> bool {
    matches!(self.child.try_wait(), Ok(None))
  }

  pub(crate) async fn kill(mut self) {
    if !self.is_running() {
      return;
    }

    if let Err(error) = self.docker.kill(&self.name).await {
      tracing::error!(
        "failed to kill container `{}`: {}",
        self.name,
        error.chain(),
      );
    }
  }

  pub(crate) async fn new(
    mut child: Child,
    docker: Arc<Docker>,
    name: String,
  ) -> Result<Self> {
    let mut stdin = child.stdin.take().unwrap();

    let mut stdout = child.stdout.take().unwrap();

    let mut ready = [0; Self::READY.len()];

    let result =
      timeout(Self::START_TIMEOUT, stdout.read_exact(&mut ready)).await;

    if !matches!(result, Ok(Ok(_))) || ready != Self::READY {
      drop(stdin);

      child.start_kill().context(error::ContainerWait)?;

      let output = child
        .wait_with_output()
        .await
        .context(error::ContainerWait)?;

      return Err(
        error::ContainerStart {
          message: output.stderr.trim_ascii().escape_ascii().to_string(),
        }
        .build(),
      );
    }

    let (sender, mut receiver) = mpsc::channel::<Vec<u8>>(Self::STDIN_CAPACITY);

    tokio::spawn(async move {
      while let Some(data) = receiver.recv().await {
        if stdin.write_all(&data).await.is_err() {
          break;
        }
      }
    });

    Ok(Self {
      stderr: child.stderr.take(),
      child,
      docker,
      events: VecDeque::new(),
      name,
      parser: StderrParser::default(),
      stdin: Some(sender),
      stdout: Some(stdout),
    })
  }

  pub(crate) async fn read(&mut self) -> Result<Option<Event>> {
    loop {
      if let Some(event) = self.events.pop_front() {
        return Ok(Some(event));
      }

      if self.stderr.is_none() && self.stdout.is_none() {
        return Ok(self.parser.finish());
      }

      select! {
        data = Self::read_pipe(&mut self.stderr) => {
          self
            .events
            .extend(self.parser.parse(&data.context(error::ContainerRead)?));
        }
        data = Self::read_pipe(&mut self.stdout) => {
          let data = data.context(error::ContainerRead)?;

          if !data.is_empty() {
            self.events.push_back(Event::Output(Output {
              data,
              stream: Stream::Stdout,
            }));
          }
        }
      }
    }
  }

  async fn read_pipe<T: AsyncRead + Unpin>(
    pipe: &mut Option<T>,
  ) -> io::Result<Vec<u8>> {
    let Some(reader) = pipe else {
      return future::pending().await;
    };

    let mut data = Vec::with_capacity(Self::READ_SIZE);

    if reader.read_buf(&mut data).await? == 0 {
      *pipe = None;
    }

    Ok(data)
  }

  pub(crate) async fn wait(&mut self) -> Result<i32> {
    self
      .child
      .wait()
      .await
      .context(error::ContainerWait)?
      .code()
      .context(error::ContainerSignal)
  }

  pub(crate) fn write(&self, data: Vec<u8>) -> bool {
    self.stdin.as_ref().is_none_or(|stdin| {
      !matches!(stdin.try_send(data), Err(TrySendError::Full(_)))
    })
  }
}
