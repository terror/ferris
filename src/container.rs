use super::*;

pub(crate) struct Container {
  child: Child,
  name: String,
  stderr: Option<ChildStderr>,
  stdin: Option<mpsc::Sender<Vec<u8>>>,
  stdout: Option<ChildStdout>,
}

impl Container {
  const FRAME_SIZE: usize = 8 * 1024;

  const READY: &[u8] = b"ready\n";

  const START_TIMEOUT: Duration = Duration::from_secs(30);

  const STDERR: u8 = 1;

  const STDIN_CAPACITY: usize = 256;

  const STDOUT: u8 = 0;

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

    if let Err(error) = Command::new("docker")
      .args(["kill", &self.name])
      .output()
      .await
    {
      tracing::error!("failed to kill container `{}`: {error}", self.name);
    }
  }

  pub(crate) async fn new(mut child: Child, name: String) -> Result<Self> {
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
      name,
      stdin: Some(sender),
      stdout: Some(stdout),
    })
  }

  pub(crate) async fn read(&mut self) -> Result<Option<Vec<u8>>> {
    while self.stderr.is_some() || self.stdout.is_some() {
      let frame = select! {
        frame = Self::read_frame(&mut self.stderr, Self::STDERR) => frame,
        frame = Self::read_frame(&mut self.stdout, Self::STDOUT) => frame,
      }
      .context(error::ContainerRead)?;

      if frame.len() > 1 {
        return Ok(Some(frame));
      }
    }

    Ok(None)
  }

  async fn read_frame<T: AsyncRead + Unpin>(
    pipe: &mut Option<T>,
    stream: u8,
  ) -> io::Result<Vec<u8>> {
    let Some(reader) = pipe else {
      return future::pending().await;
    };

    let mut frame = Vec::with_capacity(Self::FRAME_SIZE);

    frame.push(stream);

    if reader.read_buf(&mut frame).await? == 0 {
      *pipe = None;
    }

    Ok(frame)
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
