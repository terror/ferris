use super::*;

#[test]
fn bindings() {
  let path = concat!(env!("CARGO_MANIFEST_DIR"), "/www/src/lib/bindings.ts");

  let config = Config::new().with_large_int("number");

  let expected = [
    CheckRequest::decl(&config),
    CheckResponse::decl(&config),
    ClientMessage::decl(&config),
    Completion::decl(&config),
    Execution::decl(&config),
    Outcome::decl(&config),
    Output::decl(&config),
    ServerMessage::decl(&config),
    Snippet::decl(&config),
    SnippetRequest::decl(&config),
    Stream::decl(&config),
    Task::decl(&config),
  ]
  .map(|declaration| format!("\nexport {declaration}\n"))
  .concat();

  let expected = format!(
    "import type {{ CompilerDiagnostic }} from '@/lib/diagnostics';\n{expected}",
  );

  let actual = fs::read_to_string(path).unwrap_or_default();

  fs::write(path, &expected).unwrap();

  assert_eq!(actual, expected);
}
