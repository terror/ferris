use super::*;

pub(crate) struct Backup {
  pub(crate) credentials: String,
  pub(crate) path: Utf8PathBuf,
  pub(crate) snippets: Arc<Snippets>,
  pub(crate) url: String,
}

impl Backup {
  const INTERVAL: Duration = Duration::from_hours(24);

  pub(crate) async fn run(self) {
    loop {
      if let Err(error) = self.upload().await {
        tracing::error!("{}", error.chain());
      } else {
        tracing::info!("backup uploaded");
      }

      sleep(Self::INTERVAL).await;
    }
  }

  async fn upload(&self) -> Result {
    let Self {
      credentials,
      path,
      snippets,
      url,
    } = self;

    block_in_place(|| snippets.export(path))
      .context(error::BackupExport { path })?;

    Command::new("curl")
      .args(["--aws-sigv4", "aws:amz:auto:s3", "--config", "-"])
      .args(["--fail", "--retry", "3", "--show-error", "--silent"])
      .args(["--upload-file", path.as_str()])
      .arg(format!(
        "{url}/snippets-{}.jsonl",
        Timestamp::now().strftime("%d"),
      ))
      .run(format!("user = \"{credentials}\"\n").as_bytes())
      .await
      .context(error::BackupUpload)?;

    Ok(())
  }
}
