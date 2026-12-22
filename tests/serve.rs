use super::*;

#[test]
fn address_in_use() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();

  let address = listener.local_addr().unwrap();

  let output = Command::new(env!("CARGO_BIN_EXE_ferris"))
    .args(["serve", "--port", &address.port().to_string()])
    .env_remove("FERRIS_ADDRESS")
    .env_remove("RUST_BACKTRACE")
    .output()
    .unwrap();

  assert_eq!(output.status.code(), Some(1));

  assert_eq!(
    String::from_utf8(output.stderr).unwrap(),
    format!(
      "error: failed to bind listener to `{address}`\n       └─ {}\n",
      TcpListener::bind(address).unwrap_err(),
    ),
  );
}

#[cfg(unix)]
#[test]
fn terminates_gracefully() {
  assert!(Server::new().terminate().success());
}
