use super::*;

#[test]
fn snippets_are_stored() {
  let server = Server::new();

  let snippet = json!({
    "code": "foo",
    "execution": {
      "compiled": true,
      "duration": 1.5,
      "outcome": { "code": 0, "kind": "exit" },
      "output": [{ "data": "bar", "stream": "stdout" }],
      "task": "run",
    },
  });

  let url = format!("http://{}/api/snippets", server.address());

  let id = ureq::post(&url)
    .send_json(&snippet)
    .unwrap()
    .body_mut()
    .read_to_string()
    .unwrap();

  assert_eq!(
    ureq::get(format!("{url}/{id}"))
      .call()
      .unwrap()
      .body_mut()
      .read_json::<Value>()
      .unwrap(),
    snippet,
  );

  assert!(matches!(
    ureq::get(format!("{url}/foo")).call(),
    Err(ureq::Error::StatusCode(404)),
  ));

  assert_eq!(
    ureq::get(format!("http://{}/s/{id}", server.address()))
      .call()
      .unwrap()
      .headers()["x-robots-tag"],
    "noindex",
  );
}
