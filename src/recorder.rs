use super::*;

pub(crate) struct Recorder {
  compiled: bool,
  output: Vec<Output>,
  size: usize,
  start: Instant,
  task: Task,
}

impl Recorder {
  const LIMIT: usize = 1024 * 1024;

  pub(crate) fn compiled(&mut self) {
    self.compiled = true;
  }

  pub(crate) fn finish(self, outcome: Outcome) -> Execution {
    Execution {
      compiled: self.compiled,
      duration: u64::try_from(self.start.elapsed().as_millis())
        .unwrap_or(u64::MAX),
      outcome,
      output: self.output,
      task: self.task,
    }
  }

  pub(crate) fn new(task: Task) -> Self {
    Self {
      compiled: false,
      output: Vec::new(),
      size: 0,
      start: Instant::now(),
      task,
    }
  }

  pub(crate) fn record(&mut self, output: Output) -> bool {
    self.size += output.data.len();

    if self.size > Self::LIMIT {
      return false;
    }

    match self.output.last_mut() {
      Some(last)
        if last.stream == output.stream
          && output.stream != Stream::Diagnostic =>
      {
        last.data.extend(output.data);
      }
      _ => self.output.push(output),
    }

    true
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn record() {
    fn output(data: &str, stream: Stream) -> Output {
      Output {
        data: data.into(),
        stream,
      }
    }

    let mut recorder = Recorder::new(Task::Run);

    for (data, stream) in [
      ("foo", Stream::Diagnostic),
      ("bar", Stream::Diagnostic),
      ("baz", Stream::Stdout),
      ("bob", Stream::Stdout),
    ] {
      assert!(recorder.record(output(data, stream)));
    }

    assert!(
      !recorder.record(output(&"a".repeat(Recorder::LIMIT), Stream::Stdout))
    );

    assert_eq!(
      recorder.finish(Outcome::OutputLimit).output,
      [
        output("foo", Stream::Diagnostic),
        output("bar", Stream::Diagnostic),
        output("bazbob", Stream::Stdout),
      ],
    );
  }
}
