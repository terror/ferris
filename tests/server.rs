use super::*;

pub(crate) struct Server {
  _directory: TempDir,
  address: String,
  child: Child,
}

impl Server {
  pub(crate) fn address(&self) -> &str {
    &self.address
  }

  fn command(arguments: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ferris"));

    command
      .args(["serve", "--port", "0"])
      .args(arguments)
      .env_remove("FERRIS_ADDRESS")
      .stdout(Stdio::piped());

    command
  }

  pub(crate) fn get(&self, path: &str) -> Result<String, ureq::Error> {
    ureq::get(format!("http://{}{path}", self.address))
      .call()?
      .body_mut()
      .read_to_string()
  }

  pub(crate) fn new() -> Self {
    Self::with_arguments(&[])
  }

  fn spawn(command: &mut Command) -> Self {
    let directory = TempDir::new().unwrap();

    let mut child = command.current_dir(directory.path()).spawn().unwrap();

    let line = BufReader::new(child.stdout.take().unwrap())
      .lines()
      .next()
      .unwrap()
      .unwrap();

    let address = line.strip_prefix("listening on http://").unwrap();

    Self {
      _directory: directory,
      address: address.into(),
      child,
    }
  }

  #[cfg(unix)]
  pub(crate) fn terminate(&mut self) -> ExitStatus {
    let status = Command::new("kill")
      .arg(self.child.id().to_string())
      .status()
      .unwrap();

    assert!(status.success());

    self.child.wait().unwrap()
  }

  pub(crate) fn with_arguments(arguments: &[&str]) -> Self {
    Self::spawn(Self::command(arguments).env("PATH", ""))
  }

  #[cfg(unix)]
  pub(crate) fn with_railway(arguments: &[&str]) -> Self {
    Self::spawn(
      Self::command(arguments)
        .args(["--railway-environment", "bar", "--railway-project", "baz"])
        .env(
          "PATH",
          concat!(env!("CARGO_MANIFEST_DIR"), "/tests/bin:/bin:/usr/bin"),
        ),
    )
  }

  pub(crate) fn with_sandbox(arguments: &[&str]) -> Self {
    Self::spawn(&mut Self::command(arguments))
  }
}

impl Drop for Server {
  fn drop(&mut self) {
    self.child.kill().unwrap();
    self.child.wait().unwrap();
  }
}
