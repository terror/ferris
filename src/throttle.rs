use super::*;

pub(crate) struct Throttle {
  next: Instant,
}

impl Throttle {
  const BURST: Duration = Duration::from_secs(60);

  const COST: Duration = Duration::from_secs(3);

  pub(crate) fn charge(&mut self, now: Instant) -> bool {
    let next = self.next.max(now) + Self::COST;

    if next > now + Self::BURST {
      return false;
    }

    self.next = next;

    true
  }

  pub(crate) fn is_idle(&self, now: Instant) -> bool {
    self.next <= now
  }

  pub(crate) fn new(now: Instant) -> Self {
    Self { next: now }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn charge() {
    let start = Instant::now();

    let mut throttle = Throttle::new(start);

    assert!(throttle.is_idle(start));

    for _ in 0..20 {
      assert!(throttle.charge(start));
    }

    assert!(!throttle.charge(start));
    assert!(throttle.charge(start + Throttle::COST));
    assert!(!throttle.is_idle(start + Throttle::BURST));
    assert!(throttle.is_idle(start + Throttle::BURST + Throttle::COST));
  }
}
