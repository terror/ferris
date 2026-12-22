use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("failed to bind listener to `{address}`"))]
  BindListener {
    address: SocketAddr,
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to read container output"))]
  ContainerRead {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("docker was terminated by a signal"))]
  ContainerSignal { backtrace: Option<Backtrace> },
  #[snafu(display("failed to start container: {message}"))]
  ContainerStart {
    backtrace: Option<Backtrace>,
    message: String,
  },
  #[snafu(display("failed to wait for container"))]
  ContainerWait {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to run `docker`"))]
  DockerSpawn {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to get listener address"))]
  ListenerAddress {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to convert listener"))]
  ListenerIntoStandard {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to start async runtime"))]
  Runtime {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to serve requests"))]
  Serve {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to set signal handler"))]
  SignalHandler {
    backtrace: Option<Backtrace>,
    source: ctrlc::Error,
  },
}

impl Error {
  pub(crate) fn chain(&self) -> String {
    self
      .iter_chain()
      .map(ToString::to_string)
      .collect::<Vec<String>>()
      .join(": ")
  }
}
