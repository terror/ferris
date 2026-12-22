use super::*;

pub(crate) struct Server {
  address: String,
  child: Child,
}

impl Server {
  pub(crate) fn address(&self) -> &str {
    &self.address
  }

  pub(crate) fn new() -> Self {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ferris"))
      .args(["serve", "--port", "0"])
      .env_remove("FERRIS_ADDRESS")
      .stdout(Stdio::piped())
      .spawn()
      .unwrap();

    let line = BufReader::new(child.stdout.take().unwrap())
      .lines()
      .next()
      .unwrap()
      .unwrap();

    let address = line.strip_prefix("listening on http://").unwrap();

    Self {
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
}

impl Drop for Server {
  fn drop(&mut self) {
    self.child.kill().unwrap();
    self.child.wait().unwrap();
  }
}
