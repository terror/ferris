use super::*;

const SNIPPETS: TableDefinition<&str, &[u8]> = TableDefinition::new("snippets");

pub(crate) struct Snippets {
  database: Database,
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

  fn initialize(&self) -> ServerResult {
    let transaction = self.database.begin_write()?;

    transaction.open_table(SNIPPETS)?;

    transaction.commit()?;

    Ok(())
  }

  pub(crate) fn insert(&self, snippet: &Snippet) -> ServerResult<String> {
    let id = Alphanumeric.sample_string(&mut rand::rng(), Self::ID_LENGTH);

    let value = serde_json::to_vec(snippet).unwrap();

    let transaction = self.database.begin_write()?;

    transaction
      .open_table(SNIPPETS)?
      .insert(id.as_str(), value.as_slice())?;

    transaction.commit()?;

    Ok(id)
  }

  pub(crate) fn open(path: &Utf8Path) -> Result<Self> {
    let snippets = Self {
      database: Database::create(path).context(error::DatabaseOpen { path })?,
    };

    snippets
      .initialize()
      .context(error::DatabaseInitialize { path })?;

    Ok(snippets)
  }
}
