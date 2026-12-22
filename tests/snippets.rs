use super::*;

#[test]
fn code() {
  let server = Server::new();

  let id = create(&server, json!({ "code": "foo" })).unwrap();

  assert_eq!(
    get(&server, &id).unwrap(),
    json!({ "code": "foo", "execution": null }),
  );

  assert!(matches!(
    get(&server, "foo"),
    Err(ureq::Error::StatusCode(404)),
  ));

  for path in ["e", "s"] {
    let mut response =
      ureq::get(format!("http://{}/{path}/{id}", server.address()))
        .call()
        .unwrap();

    assert_eq!(response.headers()["x-robots-tag"], "noindex");

    assert!(
      response
        .body_mut()
        .read_to_string()
        .unwrap()
        .contains("<title>Rust snippet · ferris</title>")
    );
  }
}

fn create(server: &Server, snippet: Value) -> Result<String, ureq::Error> {
  ureq::post(format!("http://{}/api/snippets", server.address()))
    .send_json(snippet)?
    .body_mut()
    .read_to_string()
}

#[ignore = "requires sandbox image"]
#[test]
fn execution() {
  let server = Server::with_sandbox(&[]);

  let code = r#"fn main() { println!("foo"); }"#;

  let execution = Execution::new(&server, "run", code, "bar").id;

  assert!(matches!(
    create(&server, json!({ "code": "baz", "execution": execution })),
    Err(ureq::Error::StatusCode(404)),
  ));

  let id =
    create(&server, json!({ "code": code, "execution": execution })).unwrap();

  let mut snippet = get(&server, &id).unwrap();

  let execution = snippet["execution"].as_object_mut().unwrap();

  assert!(execution.remove("duration").unwrap().is_u64());

  assert_eq!(
    snippet,
    json!({
      "code": code,
      "execution": {
        "compiled": true,
        "outcome": { "code": 0, "kind": "exit" },
        "output": [
          { "data": "YmFy", "stream": "stdin" },
          { "data": "Zm9vCg==", "stream": "stdout" },
        ],
        "task": "run",
      },
    }),
  );
}

fn get(server: &Server, id: &str) -> Result<Value, ureq::Error> {
  ureq::get(format!("http://{}/api/snippets/{id}", server.address()))
    .call()?
    .body_mut()
    .read_json()
}

#[test]
fn storage_limit() {
  assert!(matches!(
    create(
      &Server::with_arguments(&["--storage-limit", "0"]),
      json!({ "code": "foo" }),
    ),
    Err(ureq::Error::StatusCode(507)),
  ));
}
