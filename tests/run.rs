use super::*;

#[test]
fn busy() {
  let server = Server::with_arguments(&["--run-limit", "0"]);

  assert_eq!(
    Execution::new(&server, "", "").outcome,
    json!({ "kind": "busy" }),
  );
}

#[ignore = "requires sandbox image"]
#[test]
fn compile_error() {
  let execution = Execution::new(&Server::with_sandbox(&[]), "foo", "");

  assert_eq!(execution.outcome, json!({ "code": 1, "kind": "exit" }));
  assert_eq!(execution.stdout, b"");
  assert_ne!(execution.stderr, b"");
}

#[ignore = "requires sandbox image"]
#[test]
fn isolation() {
  let execution = Execution::new(
    &Server::with_sandbox(&[]),
    r#"
      fn main() {
        println!("{}", std::fs::write("/foo", "bar").unwrap_err());
        println!("{}", std::net::TcpStream::connect("1.1.1.1:80").unwrap_err());
      }
    "#,
    "",
  );

  assert_eq!(
    String::from_utf8(execution.stdout).unwrap(),
    "Read-only file system (os error 30)\n\
     Network is unreachable (os error 101)\n",
  );
}

#[ignore = "requires sandbox image"]
#[test]
fn limits() {
  #[track_caller]
  fn case(code: &str, outcome: Value) {
    assert_eq!(
      Execution::new(&Server::with_sandbox(&["--time-limit", "3"]), code, "")
        .outcome,
      outcome,
    );
  }

  case("fn main() { loop {} }", json!({ "kind": "timeout" }));
  case(
    r#"fn main() { loop { println!("foo"); } }"#,
    json!({ "kind": "output-limit" }),
  );
  case(
    "fn main() { println!(\"{}\", vec![1u8; 2 << 30].len()); }",
    json!({ "code": 137, "kind": "exit" }),
  );
}

#[ignore = "requires sandbox image"]
#[test]
fn program() {
  let execution = Execution::new(
    &Server::with_sandbox(&[]),
    r#"
      use itertools::Itertools;

      fn main() {
        println!("{}", std::io::stdin().lines().map(Result::unwrap).join(" "));
        eprintln!("baz");
        std::process::exit(2);
      }
    "#,
    "foo\nbar\n",
  );

  assert_eq!(execution.outcome, json!({ "code": 2, "kind": "exit" }));
  assert_eq!(execution.stderr, b"baz\n");
  assert_eq!(execution.stdout, b"foo bar\n");
}

#[test]
fn sandbox_unavailable() {
  assert_eq!(
    Execution::new(&Server::new(), "", "").outcome,
    json!({ "kind": "error" }),
  );
}
