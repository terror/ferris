use super::*;

#[derive(Default)]
pub(crate) struct StderrParser {
  buffer: Vec<u8>,
  compiled: bool,
}

impl StderrParser {
  const COMPILED: &[u8] = b"compiled\n";

  pub(crate) fn finish(&mut self) -> Option<Event> {
    (!self.buffer.is_empty())
      .then(|| Event::Stderr(mem::take(&mut self.buffer)))
  }

  pub(crate) fn parse(&mut self, data: &[u8]) -> Vec<Event> {
    self.buffer.extend(data);

    let mut events = Vec::new();

    while !self.compiled
      && let Some(end) = self.buffer.iter().position(|byte| *byte == b'\n')
    {
      let line = self.buffer.drain(..=end).collect::<Vec<u8>>();

      events.push(if line == Self::COMPILED {
        self.compiled = true;
        Event::Compiled
      } else if line.starts_with(b"{") {
        Event::Diagnostic(line)
      } else {
        Event::Stderr(line)
      });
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

  #[test]
  fn parse() {
    let mut parser = StderrParser::default();

    assert_eq!(parser.parse(b"{\"foo\""), []);

    assert_eq!(
      parser.parse(b":1}\nbar\ncompiled\n{baz"),
      [
        Event::Diagnostic(b"{\"foo\":1}\n".into()),
        Event::Stderr(b"bar\n".into()),
        Event::Compiled,
        Event::Stderr(b"{baz".into()),
      ],
    );

    assert_eq!(
      parser.parse(b"compiled\n"),
      [Event::Stderr(b"compiled\n".into())],
    );

    assert_eq!(parser.finish(), None);
  }

  #[test]
  fn unterminated_line() {
    let mut parser = StderrParser::default();

    assert_eq!(parser.parse(b"foo"), []);
    assert_eq!(parser.finish(), Some(Event::Stderr(b"foo".into())));
    assert_eq!(parser.finish(), None);
  }
}
