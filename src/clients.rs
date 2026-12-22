use super::*;

pub(crate) struct Clients {
  address_header: Option<HeaderName>,
  clients: Mutex<BTreeMap<IpAddr, Arc<Client>>>,
}

impl Clients {
  fn address(&self, headers: &HeaderMap, peer: IpAddr) -> IpAddr {
    let address = self
      .address_header
      .as_ref()
      .and_then(|name| headers.get(name))
      .and_then(|value| value.to_str().ok())
      .and_then(|value| value.trim().parse::<IpAddr>().ok())
      .unwrap_or(peer)
      .to_canonical();

    match address {
      IpAddr::V4(_) => address,
      IpAddr::V6(address) => {
        Ipv6Addr::from_bits(address.to_bits() & !u128::from(u64::MAX)).into()
      }
    }
  }

  pub(crate) fn get(&self, headers: &HeaderMap, peer: IpAddr) -> Arc<Client> {
    let mut clients = self.clients.lock().unwrap();

    clients.retain(|_address, client| {
      Arc::strong_count(client) > 1 || !client.is_idle()
    });

    clients
      .entry(self.address(headers, peer))
      .or_insert_with(|| Arc::new(Client::new()))
      .clone()
  }

  pub(crate) fn new(address_header: Option<HeaderName>) -> Self {
    Self {
      address_header,
      clients: Mutex::new(BTreeMap::new()),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn address() {
    #[track_caller]
    fn case(
      name: Option<&'static str>,
      value: &str,
      peer: &str,
      expected: &str,
    ) {
      let headers = [("foo".parse().unwrap(), value.parse().unwrap())]
        .into_iter()
        .collect::<HeaderMap>();

      assert_eq!(
        Clients::new(name.map(HeaderName::from_static))
          .address(&headers, peer.parse().unwrap()),
        expected.parse::<IpAddr>().unwrap(),
      );
    }

    case(None, "5.6.7.8", "1.2.3.4", "1.2.3.4");
    case(Some("foo"), "5.6.7.8", "1.2.3.4", "5.6.7.8");
    case(Some("foo"), "bar", "1.2.3.4", "1.2.3.4");
    case(Some("foo"), "::ffff:5.6.7.8", "1.2.3.4", "5.6.7.8");
    case(Some("foo"), "1:2:3:4:5:6:7:8", "1.2.3.4", "1:2:3:4::");
  }
}
