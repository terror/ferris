use {
  self::{
    arguments::Arguments, backup::Backup, check_request::CheckRequest,
    check_response::CheckResponse, checker::Checker, client::Client,
    client_message::ClientMessage, clients::Clients,
    command_error::CommandError, command_ext::CommandExt,
    completion::Completion, connection::Connection, container::Container,
    docker::Docker, edge::Edge, entry::Entry, error::Error,
    error_ext::ErrorExt, event::Event, execution::Execution,
    executions::Executions, host::Host, instance::Instance,
    instance_status::InstanceStatus, machine::Machine,
    machine_state::MachineState, outcome::Outcome, output::Output,
    pool_state::PoolState, preview::Preview, railway::Railway,
    recorder::Recorder, run_state::RunState, sandbox::Sandbox,
    server_error::ServerError, server_message::ServerMessage, snippet::Snippet,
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
  serde::{
    Deserialize, Serialize,
    de::{DeserializeOwned, IgnoredAny},
  },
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
      Notify, OwnedSemaphorePermit, Semaphore,
      mpsc::{self, error::TrySendError},
    },
    task::block_in_place,
    time::{sleep, timeout},
  },
  tracing_subscriber::EnvFilter,
};

#[cfg(test)]
use {
  std::fs,
  ts_rs::{Config, TS},
};

mod arguments;
mod backup;
#[cfg(test)]
mod bindings;
mod check_request;
mod check_response;
mod checker;
mod client;
mod client_message;
mod clients;
mod command_error;
mod command_ext;
mod completion;
mod connection;
mod container;
mod docker;
mod edge;
mod entry;
mod error;
mod error_ext;
mod event;
mod execution;
mod executions;
mod host;
mod instance;
mod instance_status;
mod machine;
mod machine_state;
mod outcome;
mod output;
mod pool_state;
mod preview;
mod railway;
mod recorder;
mod run_state;
mod sandbox;
mod server_error;
mod server_message;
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
