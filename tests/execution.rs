use super::*;

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

#[derive(Default)]
pub(crate) struct Execution {
  pub(crate) diagnostics: Vec<Value>,
  pub(crate) id: Value,
  pub(crate) outcome: Value,
  pub(crate) stages: Vec<String>,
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

  pub(crate) fn compiled(&self) -> bool {
    self.stages.last().is_some_and(|stage| stage == "compiled")
  }

  pub(crate) fn connect(server: &Server, messages: &[Value]) -> Socket {
    let (mut socket, _response) =
      tungstenite::connect(format!("ws://{}/api/run", server.address()))
        .unwrap();

    for message in messages {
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
    Self::read(Self::connect(
      server,
      &[
        json!({ "code": code, "kind": "run", "task": task }),
        json!({ "data": stdin, "kind": "stdin" }),
        json!({ "kind": "eof" }),
      ],
    ))
  }

  pub(crate) fn read(mut socket: Socket) -> Self {
    let mut execution = Self::default();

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

          let kind = message["kind"].as_str().unwrap();

          if kind == "finished" {
            execution.id = message["execution"].take();
            execution.outcome = message["outcome"].take();
            return execution;
          }

          execution.stages.push(kind.into());
        }
        message => panic!("unexpected message {message:?}"),
      }
    }
  }
}
