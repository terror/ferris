use super::*;

pub(crate) enum StderrParser {
  Compiling { buffer: Vec<u8> },
  Running,
}

impl StderrParser {
  const COMPILED: &[u8] = b"compiled\n";

  pub(crate) fn finish(&mut self) -> Option<Event> {
    match mem::replace(self, Self::Running) {
      Self::Compiling { buffer } => Self::stderr(buffer),
      Self::Running => None,
    }
  }

  fn line(data: Vec<u8>) -> Event {
    let stream = if data.starts_with(b"{") {
      Stream::Diagnostic
    } else {
      Stream::Stderr
    };

    Event::Output(Output { data, stream })
  }

  pub(crate) fn new() -> Self {
    Self::Compiling { buffer: Vec::new() }
  }

  pub(crate) fn parse(&mut self, data: &[u8]) -> Vec<Event> {
    let Self::Compiling { buffer } = self else {
      return Self::stderr(data.into()).into_iter().collect();
    };

    buffer.extend(data);

    let mut events = Vec::new();

    while let Some(end) = buffer.iter().position(|byte| *byte == b'\n') {
      let line = buffer.drain(..=end).collect::<Vec<u8>>();

      if line == Self::COMPILED {
        events.push(Event::Compiled);
        events.extend(self.finish());
        return events;
      }

      events.push(Self::line(line));
    }

    events
  }

  fn stderr(data: Vec<u8>) -> Option<Event> {
    (!data.is_empty()).then_some(Event::Output(Output {
      data,
      stream: Stream::Stderr,
    }))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn output(data: &str, stream: Stream) -> Event {
    Event::Output(Output {
      data: data.into(),
      stream,
    })
  }

  #[test]
  fn parse() {
    let mut parser = StderrParser::new();

    assert_eq!(parser.parse(b"{\"foo\""), []);

    assert_eq!(
      parser.parse(b":1}\nbar\ncompiled\n{baz"),
      [
        output("{\"foo\":1}\n", Stream::Diagnostic),
        output("bar\n", Stream::Stderr),
        Event::Compiled,
        output("{baz", Stream::Stderr),
      ],
    );

    assert_eq!(
      parser.parse(b"compiled\n"),
      [output("compiled\n", Stream::Stderr)],
    );

    assert_eq!(parser.finish(), None);
  }

  #[test]
  fn unterminated_line() {
    let mut parser = StderrParser::new();

    assert_eq!(parser.parse(b"foo"), []);
    assert_eq!(parser.finish(), Some(output("foo", Stream::Stderr)));
    assert_eq!(parser.finish(), None);
  }
}
