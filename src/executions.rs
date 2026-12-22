use super::*;

#[derive(Default)]
pub(crate) struct Executions {
  snippets: Mutex<VecDeque<(String, Arc<Snippet>)>>,
}

impl Executions {
  const ID_LENGTH: usize = 22;

  const LIMIT: usize = 64 * 1024 * 1024;

  pub(crate) fn get(&self, id: &str) -> Option<Arc<Snippet>> {
    self
      .snippets
      .lock()
      .unwrap()
      .iter()
      .find(|(candidate, _snippet)| candidate == id)
      .map(|(_id, snippet)| snippet.clone())
  }

  pub(crate) fn insert(&self, snippet: Snippet) -> String {
    let id = Alphanumeric.sample_string(&mut rand::rng(), Self::ID_LENGTH);

    let mut snippets = self.snippets.lock().unwrap();

    snippets.push_back((id.clone(), Arc::new(snippet)));

    let mut size = snippets
      .iter()
      .map(|(_id, snippet)| snippet.size())
      .sum::<usize>();

    while size > Self::LIMIT
      && let Some((_id, snippet)) = snippets.pop_front()
    {
      size -= snippet.size();
    }

    id
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn oldest_executions_are_evicted() {
    let executions = Executions::default();

    let insert = |size| {
      executions.insert(Snippet {
        code: "a".repeat(size),
        execution: None,
      })
    };

    let foo = insert(1);
    let bar = insert(Executions::LIMIT - 1);

    assert!(executions.get(&foo).is_some());

    let baz = insert(1);

    assert!(executions.get(&foo).is_none());
    assert!(executions.get(&bar).is_some());
    assert!(executions.get(&baz).is_some());
  }
}
