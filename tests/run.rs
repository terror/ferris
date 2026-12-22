use super::*;

#[test]
fn busy() {
  let server =
    Server::with_arguments(&["--queue-limit", "0", "--run-limit", "0"]);

  assert_eq!(
    Execution::new(&server, "run", "", "").outcome,
    json!({ "kind": "busy" }),
  );
}

#[ignore = "requires sandbox image"]
#[test]
fn isolation() {
  let execution = Execution::new(
    &Server::with_sandbox(&[]),
    "run",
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
      Execution::new(
        &Server::with_sandbox(&["--time-limit", "3"]),
        "run",
        code,
        ""
      )
      .outcome,
      outcome,
    );
  }

  case(
    r#"
      fn main() {
        if std::env::args().count() > 1 {
          std::thread::park();
        }

        while std::process::Command::new("/proc/self/exe").arg("foo").spawn().is_ok() {}

        std::process::exit(
          std::io::copy(
            &mut std::io::repeat(0),
            &mut std::fs::File::create("/tmp/foo").unwrap(),
          )
          .unwrap_err()
          .raw_os_error()
          .unwrap(),
        );
      }
    "#,
    json!({ "code": 28, "kind": "exit" }),
  );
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
    "run",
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

  assert!(execution.compiled());
  assert_eq!(execution.outcome, json!({ "code": 2, "kind": "exit" }));
  assert_eq!(execution.stderr, b"baz\n");
  assert_eq!(execution.stdout, b"foo bar\n");
}

#[test]
fn queue() {
  let server = Server::with_arguments(&["--run-limit", "0"]);

  let run = json!({ "code": "", "kind": "run", "task": "run" });

  assert_eq!(
    Execution::connect(&server, &[run]).read().unwrap(),
    Message::text(r#"{"kind":"waiting"}"#),
  );
}

#[test]
fn rate_limited() {
  let server =
    Server::with_arguments(&["--queue-limit", "0", "--run-limit", "0"]);

  let run = || Execution::new(&server, "run", "", "").outcome;

  for _ in 0..20 {
    assert_eq!(run(), json!({ "kind": "busy" }));
  }

  assert_eq!(run(), json!({ "kind": "rate-limited" }));
}

#[test]
fn sandbox_unavailable() {
  let server = Server::new();

  assert_eq!(
    Execution::new(&server, "run", "", "").outcome,
    json!({ "kind": "error" }),
  );

  assert!(matches!(
    server.get("/health"),
    Err(ureq::Error::StatusCode(503)),
  ));
}

#[ignore = "requires sandbox image"]
#[test]
fn tasks() {
  #[track_caller]
  fn case(
    task: &str,
    code: &str,
    compiled: bool,
    codes: &[&str],
    exit: i32,
  ) -> Execution {
    let execution = Execution::new(&Server::with_sandbox(&[]), task, code, "");

    assert_eq!(execution.compiled(), compiled);
    assert_eq!(execution.codes(), codes);
    assert_eq!(execution.outcome, json!({ "code": exit, "kind": "exit" }));

    execution
  }

  case(
    "clippy",
    "fn main() { return; }",
    true,
    &["clippy::needless_return"],
    0,
  );

  case("run", "fn main() { foo }", false, &["E0425"], 1);

  let join = "fn main() { println!(\"{}\", itertools::join([1, 2], \" \")); }";

  assert_eq!(
    case(
      "run",
      &format!("#![feature(test)] {join}"),
      true,
      &["unused_features"],
      0
    )
    .stdout,
    b"1 2\n",
  );

  assert_eq!(case("miri", join, true, &[], 0).stdout, b"1 2\n");

  case(
    "miri",
    "fn main() { unsafe { std::ptr::null::<u8>().read_volatile(); } }",
    true,
    &[],
    1,
  );

  case("test", "#[test] fn foo() {}", true, &[], 0);
  case("test", "#[test] fn foo() { panic!() }", true, &[], 101);

  assert_eq!(
    case("format", "fn main(){}", true, &[], 0).stdout,
    b"fn main() {}\n",
  );

  assert_eq!(
    case(
      "expand",
      "macro_rules! foo { () => { fn main() {} } } foo!();",
      true,
      &[],
      0
    )
    .stdout,
    b"#![feature(prelude_import)]\n\
      extern crate std;\n\
      #[prelude_import]\n\
      use std::prelude::rust_2024::*;\n\
      macro_rules! foo {\n    () => {\n        fn main() {}\n    };\n}\n\
      fn main() {}\n",
  );

  assert!(
    String::from_utf8(
      case(
        "assembly",
        "#[unsafe(no_mangle)] pub fn foo() -> u32 { 1 } fn main() {}",
        true,
        &[],
        0
      )
      .stdout
    )
    .unwrap()
    .contains("\nfoo:\n")
  );

  assert_ne!(case("format", "fn main(", true, &[], 1).stderr, b"");
}
