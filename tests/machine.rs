use super::*;

#[test]
fn created() {
  let execution = Execution::new(&server("new", &[]), "run", "foo", "bar");

  assert_eq!(execution.outcome, json!({ "code": 0, "kind": "exit" }));
  assert_eq!(execution.stages, ["starting", "started"]);
  assert_eq!(execution.stdout, b"run\n3\nfoobar");
}

#[test]
fn exhausted() {
  assert_eq!(
    Execution::new(&server("bar", &["--machine-limit", "0"]), "run", "", "")
      .outcome,
    json!({ "kind": "exhausted" }),
  );
}

#[test]
fn one_run_at_a_time() {
  let server = server("bar", &[]);

  let run = json!({ "code": "", "kind": "run", "task": "run" });

  let mut foo = Execution::connect(&server, slice::from_ref(&run));

  while foo.read().unwrap() != Message::text(r#"{"kind":"started"}"#) {}

  let mut bar = Execution::connect(&server, &[run, json!({ "kind": "eof" })]);

  assert_eq!(bar.read().unwrap(), Message::text(r#"{"kind":"waiting"}"#),);

  drop(foo);

  assert_eq!(
    Execution::read(bar).outcome,
    json!({ "code": 0, "kind": "exit" }),
  );
}

fn server(environment: &str, arguments: &[&str]) -> Server {
  Server::with_fakes(
    &[
      &[
        "--railway-environment",
        environment,
        "--railway-project",
        "baz",
      ],
      arguments,
    ]
    .concat(),
  )
}

#[test]
fn unexpected_response() {
  assert_eq!(
    Execution::new(&server("broken", &[]), "run", "", "").outcome,
    json!({ "kind": "error" }),
  );
}
