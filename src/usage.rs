use super::*;

const USAGE: TableDefinition<&str, u64> = TableDefinition::new("usage");

pub(crate) struct Usage {
  database: Arc<Database>,
  limit: u64,
}

impl Usage {
  pub(crate) const INTERVAL: Duration = Duration::from_mins(1);

  pub(crate) fn is_exhausted(&self) -> ServerResult<bool> {
    let transaction = self.database.begin_read()?;

    let minutes = transaction
      .open_table(USAGE)?
      .get(Self::month().as_str())?
      .map_or(0, |minutes| minutes.value());

    Ok(minutes >= self.limit)
  }

  fn month() -> String {
    Timestamp::now().strftime("%Y-%m").to_string()
  }

  pub(crate) fn new(database: Arc<Database>, limit: u64) -> ServerResult<Self> {
    let transaction = database.begin_write()?;

    transaction.open_table(USAGE)?;

    transaction.commit()?;

    Ok(Self { database, limit })
  }

  pub(crate) fn record(&self) -> ServerResult {
    let month = Self::month();

    let transaction = self.database.begin_write()?;

    {
      let mut table = transaction.open_table(USAGE)?;

      let minutes = table
        .get(month.as_str())?
        .map_or(0, |minutes| minutes.value());

      table.insert(month.as_str(), minutes + 1)?;
    }

    transaction.commit()?;

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn limit() {
    let directory = tempfile::tempdir().unwrap();

    let database = Database::create(directory.path().join("foo")).unwrap();

    let usage = Usage::new(Arc::new(database), 2).unwrap();

    usage.record().unwrap();

    assert!(!usage.is_exhausted().unwrap());

    usage.record().unwrap();

    assert!(usage.is_exhausted().unwrap());
  }
}
