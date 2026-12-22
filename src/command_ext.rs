use super::*;

pub(crate) trait CommandExt {
  const LIMIT: Duration = Duration::from_mins(5);

  fn program(&self) -> String;

  async fn run(&mut self, input: &[u8]) -> Result<Vec<u8>, CommandError>;

  fn start(&mut self, stdin: Stdio) -> Result<Child, CommandError>;
}

impl CommandExt for Command {
  fn program(&self) -> String {
    self.as_std().get_program().to_str().unwrap().into()
  }

  async fn run(&mut self, input: &[u8]) -> Result<Vec<u8>, CommandError> {
    let program = self.program();

    let stdin = if input.is_empty() {
      Stdio::null()
    } else {
      Stdio::piped()
    };

    let mut child = self.kill_on_drop(true).start(stdin)?;

    let output = timeout(Self::LIMIT, async {
      if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input).await.ok();
      }

      child.wait_with_output().await
    })
    .await
    .ok()
    .context(command_error::Timeout { program: &program })?
    .context(command_error::Io { program: &program })?;

    ensure! {
      output.status.success(),
      command_error::Status {
        message: output.stderr.trim_ascii().escape_ascii().to_string(),
        program,
      },
    }

    Ok(output.stdout)
  }

  fn start(&mut self, stdin: Stdio) -> Result<Child, CommandError> {
    self
      .stderr(Stdio::piped())
      .stdin(stdin)
      .stdout(Stdio::piped())
      .spawn()
      .context(command_error::Io {
        program: self.program(),
      })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[cfg(unix)]
  #[tokio::test]
  async fn run() {
    #[track_caller]
    fn case(
      result: Result<Vec<u8>, CommandError>,
      expected: Result<&str, &str>,
    ) {
      assert_eq!(
        result.map_err(|error| error.to_string()),
        expected.map(Into::into).map_err(Into::into),
      );
    }

    case(Command::new("cat").run(b"foo").await, Ok("foo"));

    case(
      Command::new("sh")
        .args(["-c", "echo foo >&2; exit 1"])
        .run(b"")
        .await,
      Err("`sh` failed: foo"),
    );

    case(
      Command::new("foo").run(b"").await,
      Err("failed to run `foo`"),
    );
  }
}
