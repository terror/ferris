use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("failed to export snippets to `{path}`"))]
  BackupExport {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: ServerError,
  },
  #[snafu(display("failed to import snippets from `{path}`"))]
  BackupImport {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: ServerError,
  },
  #[snafu(display("failed to upload backup: {message}"))]
  BackupUpload {
    backtrace: Option<Backtrace>,
    message: String,
  },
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
  #[snafu(display("failed to run `curl`"))]
  CurlSpawn {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to initialize database at `{path}`"))]
  DatabaseInitialize {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: ServerError,
  },
  #[snafu(display("failed to open database at `{path}`"))]
  DatabaseOpen {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: redb::DatabaseError,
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
  #[snafu(display("machine did not start in time"))]
  MachineStart { backtrace: Option<Backtrace> },
  #[snafu(display("failed to read machine usage"))]
  MachineUsage {
    backtrace: Option<Backtrace>,
    source: ServerError,
  },
  #[snafu(display("`railway` failed: {message}"))]
  Railway {
    backtrace: Option<Backtrace>,
    message: String,
  },
  #[snafu(display("failed to parse Railway API response"))]
  RailwayResponse {
    backtrace: Option<Backtrace>,
    source: serde_json::Error,
  },
  #[snafu(display("failed to run `railway`"))]
  RailwaySpawn {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("`railway` timed out"))]
  RailwayTimeout { backtrace: Option<Backtrace> },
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
