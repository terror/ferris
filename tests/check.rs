use super::*;

#[ignore = "requires sandbox image"]
#[test]
fn check() {
  let server = Server::with_sandbox(&[]);

  let mut socket = connect(&server);

  let mut codes = |code: &str| {
    socket
      .send(Message::text(json!({ "code": code }).to_string()))
      .unwrap();

    let response =
      serde_json::from_str::<Value>(socket.read().unwrap().to_text().unwrap())
        .unwrap();

    response["diagnostics"]
      .as_array()
      .unwrap()
      .iter()
      .filter_map(|diagnostic| diagnostic["code"]["code"].as_str())
      .map(Into::into)
      .collect::<Vec<String>>()
  };

  assert_eq!(codes("fn main() { foo }"), ["E0425"]);
  assert_eq!(
    codes("fn main() { itertools::join([1], \"\"); }"),
    Vec::<String>::new(),
  );
  assert_eq!(codes("#![feature(test)] fn main() {}"), ["unused_features"],);
}

fn connect(server: &Server) -> WebSocket<MaybeTlsStream<TcpStream>> {
  let (socket, _response) =
    tungstenite::connect(format!("ws://{}/api/check", server.address()))
      .unwrap();

  socket
}

#[test]
fn limit() {
  let server = Server::with_arguments(&["--check-limit", "0"]);

  assert!(connect(&server).read().is_err());
}
