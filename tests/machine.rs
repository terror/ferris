use super::*;

#[test]
fn exhausted() {
  assert_eq!(
    Execution::new(
      &Server::with_railway(&["--machine-limit", "0"]),
      "run",
      "",
      "",
    )
    .outcome,
    json!({ "kind": "exhausted" }),
  );
}

#[test]
fn run() {
  let server = Server::with_railway(&[]);

  let execution = Execution::new(&server, "run", "", "");

  assert!(execution.starting);
  assert_eq!(execution.outcome, json!({ "code": 0, "kind": "exit" }));
  assert_eq!(execution.stdout, b"run\n");
  assert_eq!(server.get("/health").unwrap(), "ok");
}
