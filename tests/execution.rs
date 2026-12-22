use super::*;

pub(crate) struct Execution {
  pub(crate) outcome: Value,
  pub(crate) stderr: Vec<u8>,
  pub(crate) stdout: Vec<u8>,
}

impl Execution {
  pub(crate) fn new(server: &Server, code: &str, stdin: &str) -> Self {
    let (mut socket, _response) =
      tungstenite::connect(format!("ws://{}/api/run", server.address()))
        .unwrap();

    for message in [
      json!({ "code": code, "kind": "run" }),
      json!({ "data": stdin, "kind": "stdin" }),
      json!({ "kind": "eof" }),
    ] {
      socket.send(Message::text(message.to_string())).unwrap();
    }

    let mut stderr = Vec::new();
    let mut stdout = Vec::new();

    loop {
      match socket.read().unwrap() {
        Message::Binary(frame) => match frame[0] {
          0 => stdout.extend(&frame[1..]),
          1 => stderr.extend(&frame[1..]),
          stream => panic!("unexpected stream {stream}"),
        },
        Message::Text(text) => {
          return Self {
            outcome: serde_json::from_str(&text).unwrap(),
            stderr,
            stdout,
          };
        }
        message => panic!("unexpected message {message:?}"),
      }
    }
  }
}
