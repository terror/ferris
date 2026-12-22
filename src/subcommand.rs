use super::*;

mod restore;
mod serve;

#[derive(clap::Subcommand)]
pub(crate) enum Subcommand {
  #[command(about = "Restore snippets from a backup")]
  Restore(restore::Restore),
  #[command(about = "Run the web server")]
  Serve(serve::Serve),
}

impl Subcommand {
  pub(crate) fn run(self) -> Result {
    match self {
      Self::Restore(restore) => restore.run(),
      Self::Serve(serve) => serve.run(),
    }
  }
}
