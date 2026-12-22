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
  let execution = Execution::new(&Server::with_railway(&[]), "run", "", "");

  assert!(execution.starting);
  assert_eq!(execution.outcome, json!({ "code": 0, "kind": "exit" }));
  assert_eq!(execution.stdout, b"run\n");
}
