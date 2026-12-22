use super::*;

pub(crate) trait ErrorExt {
  fn chain(&self) -> String;
}

impl<T: std::error::Error + 'static> ErrorExt for T {
  fn chain(&self) -> String {
    iter::successors(Some(self as &dyn std::error::Error), |error| {
      error.source()
    })
    .map(ToString::to_string)
    .collect::<Vec<String>>()
    .join(": ")
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn chain() {
    assert_eq!(
      Error::Runtime {
        backtrace: None,
        source: io::Error::other("foo"),
      }
      .chain(),
      "failed to start async runtime: foo",
    );
  }
}
