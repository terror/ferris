use {
  self::{
    arguments::Arguments, client_message::ClientMessage,
    connection::Connection, container::Container, docker::Docker, error::Error,
    event::Event, outcome::Outcome, sandbox::Sandbox,
    server_error::ServerError, stderr_parser::StderrParser,
    subcommand::Subcommand, task::Task,
  },
  axum::{
    Extension,
    extract::ws::{Message, WebSocket},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
  },
  clap::Parser,
  rand::distr::{Alphanumeric, SampleString},
  serde::{Deserialize, Serialize},
  snafu::{ErrorCompat, OptionExt, ResultExt, Snafu},
  std::{
    backtrace::{Backtrace, BacktraceStatus},
    borrow::Cow,
    collections::VecDeque,
    future, io, mem,
    net::{IpAddr, SocketAddr},
    num::NonZeroUsize,
    process::{self, ExitCode, Stdio},
    sync::{Arc, Mutex},
    time::Duration,
  },
  strum::IntoStaticStr,
  tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    process::{Child, ChildStderr, ChildStdout, Command},
    select,
    sync::{
      Semaphore, SemaphorePermit,
      mpsc::{self, error::TrySendError},
    },
    time::timeout,
  },
  tracing_subscriber::EnvFilter,
};

mod arguments;
mod client_message;
mod connection;
mod container;
mod docker;
mod error;
mod event;
mod outcome;
mod sandbox;
mod server_error;
mod stderr_parser;
mod subcommand;
mod task;

type Result<T = (), E = Error> = std::result::Result<T, E>;
type ServerResult<T = ()> = Result<T, ServerError>;

pub fn run() -> ExitCode {
  tracing_subscriber::fmt()
    .with_env_filter(EnvFilter::from_default_env())
    .with_writer(io::stderr)
    .init();

  if let Err(error) = Arguments::parse().run() {
    eprintln!("error: {error}");

    for cause in error.iter_chain().skip(1) {
      eprintln!("       └─ {cause}");
    }

    if let Some(backtrace) = ErrorCompat::backtrace(&error)
      && backtrace.status() == BacktraceStatus::Captured
    {
      eprintln!();
      eprintln!("backtrace:");
      eprintln!("{backtrace}");
    }

    return ExitCode::FAILURE;
  }

  ExitCode::SUCCESS
}
