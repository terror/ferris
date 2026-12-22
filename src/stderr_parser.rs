use super::*;

#[derive(Default)]
pub(crate) struct StderrParser {
  buffer: Vec<u8>,
  compiled: bool,
}

impl StderrParser {
  const COMPILED: &[u8] = b"compiled\n";

  pub(crate) fn finish(&mut self) -> Option<Event> {
    (!self.buffer.is_empty()).then(|| {
      Event::Output(Output {
        data: mem::take(&mut self.buffer),
        stream: Stream::Stderr,
      })
    })
  }

  pub(crate) fn parse(&mut self, data: &[u8]) -> Vec<Event> {
    self.buffer.extend(data);

    let mut events = Vec::new();

    while !self.compiled
      && let Some(end) = self.buffer.iter().position(|byte| *byte == b'\n')
    {
      let line = self.buffer.drain(..=end).collect::<Vec<u8>>();

      if line == Self::COMPILED {
        self.compiled = true;
        events.push(Event::Compiled);
      } else {
        let stream = if line.starts_with(b"{") {
          Stream::Diagnostic
        } else {
          Stream::Stderr
        };

        events.push(Event::Output(Output { data: line, stream }));
      }
    }

    if self.compiled {
      events.extend(self.finish());
    }

    events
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
    let mut parser = StderrParser::default();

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
    let mut parser = StderrParser::default();

    assert_eq!(parser.parse(b"foo"), []);
    assert_eq!(parser.finish(), Some(output("foo", Stream::Stderr)));
    assert_eq!(parser.finish(), None);
  }
}
