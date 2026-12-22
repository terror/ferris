use super::*;

#[derive(Parser)]
pub(crate) struct Restore {
  #[arg(help = "Read snippets from <BACKUP>", value_hint = ValueHint::FilePath)]
  backup: Utf8PathBuf,
  #[arg(
    default_value = "ferris.redb",
    env = "FERRIS_DATABASE",
    help = "Restore snippets to <DATABASE>",
    long,
    value_hint = ValueHint::FilePath
  )]
  database: Utf8PathBuf,
}

impl Restore {
  pub(crate) fn run(self) -> Result {
    let path = &self.database;

    let database =
      Database::create(path).context(error::DatabaseOpen { path })?;

    let snippets = Snippets::new(Arc::new(database), 0)
      .context(error::DatabaseInitialize { path })?;

    snippets
      .import(&self.backup)
      .context(error::BackupImport { path: &self.backup })
  }
}
