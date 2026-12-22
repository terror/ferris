use {
  self::static_asset::StaticAsset,
  super::*,
  axum::{
    Json, Router,
    extract::{ConnectInfo, DefaultBodyLimit, Path, Request, WebSocketUpgrade},
    http::{HeaderValue, Uri},
    middleware::{self, Next},
    routing::{get, post},
  },
  axum_server::Handle,
  tokio::runtime,
  tower_http::{
    compression::CompressionLayer, set_header::SetResponseHeaderLayer,
  },
};

mod static_asset;

type ClientsExtension = Extension<Arc<Clients>>;
type ExecutionsExtension = Extension<Arc<Executions>>;
type SandboxExtension = Extension<Arc<Sandbox>>;
type SnippetsExtension = Extension<Arc<Snippets>>;

#[derive(Parser)]
pub(crate) struct Serve {
  #[arg(
    default_value = "127.0.0.1",
    env = "FERRIS_ADDRESS",
    help = "Listen on <ADDRESS>",
    long
  )]
  address: IpAddr,
  #[arg(
    env = "FERRIS_BACKUP_CREDENTIALS",
    help = "Sign backup uploads with <KEY_ID:SECRET>",
    hide_env_values = true,
    long,
    requires = "backup_url",
    value_name = "KEY_ID:SECRET"
  )]
  backup_credentials: Option<String>,
  #[arg(
    env = "FERRIS_BACKUP_URL",
    help = "Upload snippets to S3-compatible bucket <URL> every day",
    long,
    requires = "backup_credentials",
    value_name = "URL"
  )]
  backup_url: Option<String>,
  #[arg(
    default_value_t = 4,
    env = "FERRIS_CHECK_LIMIT",
    help = "Check code as it is typed for at most <COUNT> people at once",
    long,
    value_name = "COUNT"
  )]
  check_limit: usize,
  #[arg(
    env = "FERRIS_CLIENT_ADDRESS_HEADER",
    help = "Read client addresses from <HEADER>, which a trusted proxy must set",
    long,
    value_name = "HEADER"
  )]
  client_address_header: Option<HeaderName>,
  #[arg(
    default_value = "ferris.redb",
    env = "FERRIS_DATABASE",
    help = "Store snippets in <DATABASE>",
    long,
    value_hint = ValueHint::FilePath
  )]
  database: Utf8PathBuf,
  #[arg(
    default_value_t = 100,
    env = "FERRIS_MACHINE_LIMIT",
    help = "Stop runs once the Railway machine has been awake for <HOURS> in a month",
    long,
    value_name = "HOURS"
  )]
  machine_limit: u32,
  #[arg(default_value_t = 8080, env = "PORT", help = "Listen on <PORT>", long)]
  port: u16,
  #[arg(
    default_value_t = 16,
    env = "FERRIS_QUEUE_LIMIT",
    help = "Allow at most <COUNT> runs to wait for a turn",
    long,
    value_name = "COUNT"
  )]
  queue_limit: usize,
  #[arg(
    env = "FERRIS_RAILWAY_ENVIRONMENT",
    help = "Run containers on a Railway machine in environment <ID>",
    long,
    requires = "railway_project",
    value_name = "ID"
  )]
  railway_environment: Option<String>,
  #[arg(
    env = "RAILWAY_PROJECT_ID",
    help = "Use Railway project <ID>",
    long,
    value_name = "ID"
  )]
  railway_project: Option<String>,
  #[arg(
    default_value_t = 4,
    env = "FERRIS_RUN_LIMIT",
    help = "Allow at most <COUNT> concurrent runs",
    long,
    value_name = "COUNT"
  )]
  run_limit: usize,
  #[arg(
    default_value = "ferris-sandbox",
    env = "FERRIS_SANDBOX_IMAGE",
    help = "Run code in containers created from <IMAGE>",
    long,
    value_name = "IMAGE"
  )]
  sandbox_image: String,
  #[arg(
    env = "FERRIS_SANDBOX_RUNTIME",
    help = "Run containers with OCI runtime <RUNTIME>",
    long,
    value_name = "RUNTIME"
  )]
  sandbox_runtime: Option<String>,
  #[arg(
    default_value_t = 1024,
    env = "FERRIS_STORAGE_LIMIT",
    help = "Stop saving snippets once they take up <MEBIBYTES>",
    long,
    value_name = "MEBIBYTES"
  )]
  storage_limit: u32,
  #[arg(
    default_value_t = 30,
    env = "FERRIS_TIME_LIMIT",
    help = "Stop runs after <SECONDS>",
    long,
    value_name = "SECONDS"
  )]
  time_limit: u32,
  #[arg(
    default_value = "2",
    env = "FERRIS_WARM_LIMIT",
    help = "Keep <COUNT> idle containers ready",
    long,
    value_name = "COUNT"
  )]
  warm_limit: NonZeroUsize,
}

impl Serve {
  const MESSAGE_LIMIT: usize = 256 * 1024;

  const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);

  const SNIPPET_LIMIT: usize = 512 * 1024;

  async fn bind(&self) -> Result<std::net::TcpListener> {
    let address = SocketAddr::new(self.address, self.port);

    TcpListener::bind(address)
      .await
      .context(error::BindListener { address })?
      .into_std()
      .context(error::ListenerIntoStandard)
  }

  async fn check(
    clients: ClientsExtension,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Extension(sandbox): SandboxExtension,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
  ) -> Response {
    let client = clients.get(&headers, peer.ip());

    upgrade
      .max_message_size(Self::MESSAGE_LIMIT)
      .on_upgrade(|socket| Checker::new(client, sandbox, socket).run())
  }

  async fn create_snippet(
    clients: ClientsExtension,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    executions: ExecutionsExtension,
    headers: HeaderMap,
    snippets: SnippetsExtension,
    Json(SnippetRequest { code, execution }): Json<SnippetRequest>,
  ) -> ServerResult<String> {
    ensure! {
      clients.get(&headers, peer.ip()).charge(),
      server_error::RateLimited,
    }

    let snippet = match execution {
      None => Arc::new(Snippet {
        code,
        execution: None,
      }),
      Some(id) => executions
        .get(&id)
        .filter(|snippet| snippet.code == code)
        .context(server_error::ExecutionNotFound { id })?,
    };

    block_in_place(|| snippets.insert(&snippet))
  }

  async fn execute(
    clients: ClientsExtension,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Extension(executions): ExecutionsExtension,
    Extension(sandbox): SandboxExtension,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
  ) -> Response {
    let client = clients.get(&headers, peer.ip());

    upgrade
      .max_message_size(Self::MESSAGE_LIMIT)
      .on_upgrade(|socket| {
        Connection::new(client, executions, sandbox, socket).run()
      })
  }

  async fn fallback(uri: Uri) -> ServerResult<StaticAsset> {
    StaticAsset::get(uri.path().trim_start_matches('/'))
  }

  fn handle() -> Result<Handle<SocketAddr>> {
    let handle = Handle::new();

    {
      let handle = handle.clone();

      let mut shutting_down = false;

      ctrlc::set_handler(move || {
        if shutting_down {
          process::exit(1);
        }

        handle.graceful_shutdown(Some(Self::SHUTDOWN_TIMEOUT));

        shutting_down = true;
      })
      .context(error::SignalHandler)?;
    }

    Ok(handle)
  }

  async fn health(
    Extension(sandbox): SandboxExtension,
  ) -> ServerResult<&'static str> {
    ensure!(sandbox.is_healthy(), server_error::SandboxUnavailable);

    Ok("ok")
  }

  async fn log_layer(request: Request, next: Next) -> Response {
    let method = request.method().clone();

    let uri = request.uri().clone();

    let response = next.run(request).await;

    if let Some(error) = response.extensions().get::<Arc<ServerError>>()
      && response.status().is_server_error()
    {
      tracing::error!("{method} {uri}: {}", error.chain());
    }

    response
  }

  fn router(
    clients: Clients,
    sandbox: Arc<Sandbox>,
    snippets: Arc<Snippets>,
  ) -> Router {
    Router::new()
      .route("/api/check", get(Self::check))
      .route("/api/run", get(Self::execute))
      .route(
        "/api/snippets",
        post(Self::create_snippet)
          .layer(DefaultBodyLimit::max(Self::SNIPPET_LIMIT)),
      )
      .route("/api/snippets/{id}", get(Self::snippet))
      .route("/e/{id}", get(Self::shared))
      .route("/health", get(Self::health))
      .route("/s/{id}", get(Self::shared))
      .fallback(Self::fallback)
      .layer(middleware::from_fn(Self::log_layer))
      .layer(Extension(Arc::new(clients)))
      .layer(Extension(Arc::new(Executions::default())))
      .layer(Extension(sandbox))
      .layer(Extension(snippets))
      .layer(CompressionLayer::new())
      .layer(SetResponseHeaderLayer::overriding(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
      ))
  }

  pub(crate) fn run(self) -> Result {
    runtime::Builder::new_multi_thread()
      .enable_all()
      .build()
      .context(error::Runtime)?
      .block_on(self.serve())
  }

  fn sandbox(self, database: Arc<Database>) -> Result<Arc<Sandbox>> {
    let host = match self.railway_environment.zip(self.railway_project) {
      Some((environment, project)) => Host::Railway(Machine::new(
        self.sandbox_image.clone(),
        Railway {
          environment,
          project,
        },
        Usage::new(database, u64::from(self.machine_limit) * 60).context(
          error::DatabaseInitialize {
            path: self.database,
          },
        )?,
      )),
      None => Host::Local,
    };

    Ok(Sandbox::new(
      self.check_limit,
      Docker {
        host,
        image: self.sandbox_image,
        runtime: self.sandbox_runtime,
        time_limit: Duration::from_secs(self.time_limit.into()),
      },
      self.queue_limit,
      self.run_limit,
      self.warm_limit,
    ))
  }

  async fn serve(self) -> Result {
    let handle = Self::handle()?;

    let listener = self.bind().await?;

    let address = listener.local_addr().context(error::ListenerAddress)?;

    let path = &self.database;

    let database =
      Arc::new(Database::create(path).context(error::DatabaseOpen { path })?);

    let snippets = Arc::new(
      Snippets::new(
        database.clone(),
        u64::from(self.storage_limit) * 1024 * 1024,
      )
      .context(error::DatabaseInitialize { path })?,
    );

    self.spawn_backup(&snippets);

    let clients = Clients::new(self.client_address_header.clone());

    let sandbox = self.sandbox(database)?;

    println!("listening on http://{address}");

    axum_server::from_tcp(listener)
      .context(error::Serve)?
      .handle(handle)
      .serve(
        Self::router(clients, sandbox, snippets)
          .into_make_service_with_connect_info::<SocketAddr>(),
      )
      .await
      .context(error::Serve)
  }

  async fn shared(
    snippets: SnippetsExtension,
    Path(id): Path<String>,
  ) -> ServerResult<Response> {
    let index = StaticAsset::get("")?;

    let index = match block_in_place(|| snippets.get(&id)) {
      Ok(snippet) => {
        index.with_preview(&serde_json::from_slice::<Preview>(&snippet)?)
      }
      Err(ServerError::SnippetNotFound { .. }) => index,
      Err(error) => return Err(error),
    };

    Ok(([("x-robots-tag", "noindex")], index).into_response())
  }

  async fn snippet(
    snippets: SnippetsExtension,
    Path(id): Path<String>,
  ) -> ServerResult<Response> {
    let snippet = block_in_place(|| snippets.get(&id))?;

    Ok(
      (
        [
          (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
          (header::CONTENT_TYPE, "application/json"),
        ],
        snippet,
      )
        .into_response(),
    )
  }

  fn spawn_backup(&self, snippets: &Arc<Snippets>) {
    if let Some((credentials, url)) =
      self.backup_credentials.clone().zip(self.backup_url.clone())
    {
      tokio::spawn(
        Backup {
          credentials,
          path: self.database.with_extension("jsonl"),
          snippets: snippets.clone(),
          url,
        }
        .run(),
      );
    }
  }
}
