use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum CommandError {
  #[snafu(display("failed to run `{program}`"))]
  Io { program: String, source: io::Error },
  #[snafu(display("`{program}` failed: {message}"))]
  Status { message: String, program: String },
  #[snafu(display("`{program}` timed out"))]
  Timeout { program: String },
}
