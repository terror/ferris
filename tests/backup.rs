use super::*;

#[test]
fn restore_and_upload() {
  let directory = TempDir::new().unwrap();

  let snippets =
    "{\"id\":\"foo\",\"snippet\":{\"code\":\"bar\",\"execution\":null}}\n";

  let backup = directory.path().join("foo");

  fs::write(&backup, snippets).unwrap();

  let database = directory.path().join("bar.redb");

  let status = Command::new(env!("CARGO_BIN_EXE_ferris"))
    .arg("restore")
    .arg(&backup)
    .arg("--database")
    .arg(&database)
    .status()
    .unwrap();

  assert!(status.success());

  let server = Server::with_fakes(&[
    "--backup-credentials",
    "baz:bob",
    "--backup-url",
    "http://foo",
    "--database",
    database.to_str().unwrap(),
  ]);

  assert_eq!(
    server.get("/api/snippets/foo").unwrap(),
    r#"{"code":"bar","execution":null}"#,
  );

  let uploaded = directory.path().join("bar.jsonl.uploaded");

  while !uploaded.exists() {
    thread::sleep(Duration::from_millis(10));
  }

  assert_eq!(
    fs::read_to_string(uploaded).unwrap(),
    format!(
      "--aws-sigv4 aws:amz:auto:s3 --config - --fail --retry 3 --show-error \
      --silent --upload-file {} http://foo/snippets-{}.jsonl\n\
      user = \"baz:bob\"\n\
      {snippets}",
      directory.path().join("bar.jsonl").display(),
      Timestamp::now().strftime("%d"),
    ),
  );
}
