use super::*;

pub(crate) struct Execution {
  pub(crate) compiled: bool,
  pub(crate) diagnostics: Vec<Value>,
  pub(crate) id: Value,
  pub(crate) outcome: Value,
  pub(crate) starting: bool,
  pub(crate) stderr: Vec<u8>,
  pub(crate) stdout: Vec<u8>,
}

impl Execution {
  pub(crate) fn codes(&self) -> Vec<&str> {
    self
      .diagnostics
      .iter()
      .filter_map(|diagnostic| diagnostic["code"]["code"].as_str())
      .collect()
  }

  pub(crate) fn connect(
    server: &Server,
    task: &str,
    code: &str,
    stdin: &str,
  ) -> WebSocket<MaybeTlsStream<TcpStream>> {
    let (mut socket, _response) =
      tungstenite::connect(format!("ws://{}/api/run", server.address()))
        .unwrap();

    for message in [
      json!({ "code": code, "kind": "run", "task": task }),
      json!({ "data": stdin, "kind": "stdin" }),
      json!({ "kind": "eof" }),
    ] {
      socket.send(Message::text(message.to_string())).unwrap();
    }

    socket
  }

  pub(crate) fn new(
    server: &Server,
    task: &str,
    code: &str,
    stdin: &str,
  ) -> Self {
    let mut socket = Self::connect(server, task, code, stdin);

    let mut execution = Self {
      compiled: false,
      diagnostics: Vec::new(),
      id: Value::Null,
      outcome: Value::Null,
      starting: false,
      stderr: Vec::new(),
      stdout: Vec::new(),
    };

    loop {
      match socket.read().unwrap() {
        Message::Binary(frame) => match frame[0] {
          0 => execution.stdout.extend(&frame[1..]),
          1 => execution.stderr.extend(&frame[1..]),
          2 => execution
            .diagnostics
            .push(serde_json::from_slice(&frame[1..]).unwrap()),
          stream => panic!("unexpected stream {stream}"),
        },
        Message::Text(text) => {
          let mut message = serde_json::from_str::<Value>(&text).unwrap();

          if message == json!({ "kind": "compiled" }) {
            execution.compiled = true;
          } else if message == json!({ "kind": "starting" }) {
            execution.starting = true;
          } else if message != json!({ "kind": "started" }) {
            execution.id = message
              .as_object_mut()
              .unwrap()
              .remove("execution")
              .unwrap();
            execution.outcome = message;
            return execution;
          }
        }
        message => panic!("unexpected message {message:?}"),
      }
    }
  }
}
