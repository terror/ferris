use super::*;

const SNIPPETS: TableDefinition<&str, &[u8]> = TableDefinition::new("snippets");

pub(crate) struct Snippets {
  database: Arc<Database>,
  limit: u64,
  size: AtomicU64,
}

impl Snippets {
  const ID_LENGTH: usize = 12;

  pub(crate) fn export(&self, path: &Utf8Path) -> ServerResult {
    let transaction = self.database.begin_read()?;

    let mut file = BufWriter::new(File::create(path)?);

    for entry in transaction.open_table(SNIPPETS)?.iter()? {
      let (id, snippet) = entry?;

      serde_json::to_writer(
        &mut file,
        &Entry {
          id: id.value().into(),
          snippet: serde_json::from_slice(snippet.value())?,
        },
      )?;

      file.write_all(b"\n")?;
    }

    file.flush()?;

    Ok(())
  }

  pub(crate) fn get(&self, id: &str) -> ServerResult<Vec<u8>> {
    let transaction = self.database.begin_read()?;

    transaction
      .open_table(SNIPPETS)?
      .get(id)?
      .map(|snippet| snippet.value().into())
      .context(server_error::SnippetNotFound { id })
  }

  pub(crate) fn import(&self, path: &Utf8Path) -> ServerResult {
    let transaction = self.database.begin_write()?;

    {
      let mut table = transaction.open_table(SNIPPETS)?;

      for line in BufReader::new(File::open(path)?).lines() {
        let Entry { id, snippet } = serde_json::from_str(&line?)?;

        table.insert(id.as_str(), snippet.get().as_bytes())?;
      }
    }

    transaction.commit()?;

    Ok(())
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

  pub(crate) fn new(database: Arc<Database>, limit: u64) -> ServerResult<Self> {
    let size = Self::measure(&database)?;

    Ok(Self {
      database,
      limit,
      size: AtomicU64::new(size),
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn export_and_import() {
    let directory = tempfile::tempdir().unwrap();

    let directory = Utf8Path::from_path(directory.path()).unwrap();

    let open = |name| {
      let database = Database::create(directory.join(name)).unwrap();

      Snippets::new(Arc::new(database), 1024).unwrap()
    };

    let foo = open("foo");

    let id = foo
      .insert(&Snippet {
        code: "bar\n".into(),
        execution: None,
      })
      .unwrap();

    let path = directory.join("baz");

    foo.export(&path).unwrap();

    let bob = open("bob");

    bob.import(&path).unwrap();

    assert_eq!(bob.get(&id).unwrap(), foo.get(&id).unwrap());
  }
}
