use {
  self::{
    arguments::Arguments, backup::Backup, client::Client,
    client_message::ClientMessage, clients::Clients, completion::Completion,
    connection::Connection, container::Container, docker::Docker, entry::Entry,
    error::Error, error_ext::ErrorExt, event::Event, execution::Execution,
    executions::Executions, host::Host, machine::Machine, outcome::Outcome,
    output::Output, preview::Preview, recorder::Recorder, sandbox::Sandbox,
    server_error::ServerError, snippet::Snippet,
    snippet_request::SnippetRequest, snippets::Snippets,
    stderr_parser::StderrParser, stream::Stream, subcommand::Subcommand,
    task::Task, throttle::Throttle, usage::Usage,
  },
  axum::{
    Extension,
    extract::ws::{Message, WebSocket},
    http::{HeaderMap, HeaderName, StatusCode, header},
    response::{IntoResponse, Response},
  },
  camino::{Utf8Path, Utf8PathBuf},
  clap::{Parser, ValueHint},
  jiff::Timestamp,
  rand::distr::{Alphanumeric, SampleString},
  redb::{Database, ReadableDatabase, ReadableTable, TableDefinition},
  serde::{Deserialize, Serialize},
  serde_json::{Value, json, value::RawValue},
  serde_with::{base64::Base64, serde_as},
  snafu::{ErrorCompat, OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::{Backtrace, BacktraceStatus},
    borrow::Cow,
    collections::{BTreeMap, VecDeque},
    fmt::{self, Display, Formatter},
    fs::File,
    future,
    io::{self, BufRead, BufReader, BufWriter, Write},
    iter, mem,
    net::{IpAddr, Ipv6Addr, SocketAddr},
    num::NonZeroUsize,
    pin::pin,
    process::{self, ExitCode, Stdio},
    sync::{
      Arc, Mutex,
      atomic::{self, AtomicBool, AtomicU64},
    },
    time::{Duration, Instant},
  },
  strum::IntoStaticStr,
  tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    process::{Child, ChildStderr, ChildStdout, Command},
    select,
    sync::{
      Notify, Semaphore, SemaphorePermit,
      mpsc::{self, error::TrySendError},
    },
    task::block_in_place,
    time::{sleep, timeout},
  },
  tracing_subscriber::EnvFilter,
};

mod arguments;
mod backup;
mod client;
mod client_message;
mod clients;
mod completion;
mod connection;
mod container;
mod docker;
mod entry;
mod error;
mod error_ext;
mod event;
mod execution;
mod executions;
mod host;
mod machine;
mod outcome;
mod output;
mod preview;
mod recorder;
mod sandbox;
mod server_error;
mod snippet;
mod snippet_request;
mod snippets;
mod stderr_parser;
mod stream;
mod subcommand;
mod task;
mod throttle;
mod usage;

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
