use super::*;

const SNIPPETS: TableDefinition<&str, &[u8]> = TableDefinition::new("snippets");

pub(crate) struct Snippets {
  database: Database,
  limit: u64,
  size: AtomicU64,
}

impl Snippets {
  const ID_LENGTH: usize = 12;

  pub(crate) fn get(&self, id: &str) -> ServerResult<Vec<u8>> {
    let transaction = self.database.begin_read()?;

    transaction
      .open_table(SNIPPETS)?
      .get(id)?
      .map(|snippet| snippet.value().into())
      .context(server_error::SnippetNotFound { id })
  }

  pub(crate) fn insert(&self, snippet: &Snippet) -> ServerResult<String> {
    let id = Alphanumeric.sample_string(&mut rand::rng(), Self::ID_LENGTH);

    let value = serde_json::to_vec(snippet).unwrap();

    let size = value.len() as u64;

    ensure! {
      self.size.load(atomic::Ordering::Relaxed) + size <= self.limit,
      server_error::StorageFull,
    }

    let transaction = self.database.begin_write()?;

    transaction
      .open_table(SNIPPETS)?
      .insert(id.as_str(), value.as_slice())?;

    transaction.commit()?;

    self.size.fetch_add(size, atomic::Ordering::Relaxed);

    Ok(id)
  }

  fn measure(database: &Database) -> ServerResult<u64> {
    let transaction = database.begin_write()?;

    let size = transaction.open_table(SNIPPETS)?.iter()?.try_fold(
      0,
      |size, entry| {
        entry.map(|(_id, snippet)| size + snippet.value().len() as u64)
      },
    )?;

    transaction.commit()?;

    Ok(size)
  }

  pub(crate) fn open(path: &Utf8Path, limit: u64) -> Result<Self> {
    let database =
      Database::create(path).context(error::DatabaseOpen { path })?;

    let size =
      Self::measure(&database).context(error::DatabaseInitialize { path })?;

    Ok(Self {
      database,
      limit,
      size: AtomicU64::new(size),
    })
  }
}
