use super::*;

pub(crate) struct Server;

impl Server {
  fn router() -> Router {
    Router::new()
      .route("/health", get(async || "ok"))
      .fallback_service(get(async |uri: Uri| Assets::respond(&uri)))
      .layer(CompressionLayer::new())
      .layer(TraceLayer::new_for_http())
  }

  pub(crate) async fn run(address: SocketAddr) -> Result {
    let listener = TcpListener::bind(address)
      .await
      .context(error::BindListener { address })?;

    println!(
      "listening on http://{}",
      listener.local_addr().context(error::ListenerAddress)?,
    );

    axum::serve(listener, Self::router())
      .with_graceful_shutdown(Self::shutdown())
      .await
      .context(error::Serve)
  }

  async fn shutdown() {
    let interrupt = async {
      if signal::ctrl_c().await.is_err() {
        future::pending::<()>().await;
      }
    };

    #[cfg(unix)]
    let terminate = async {
      match signal::unix::signal(signal::unix::SignalKind::terminate()) {
        Ok(mut signal) => {
          signal.recv().await;
        }
        Err(_) => future::pending().await,
      }
    };

    #[cfg(not(unix))]
    let terminate = future::pending::<()>();

    select! {
      () = interrupt => {}
      () = terminate => {}
    }
  }
}
