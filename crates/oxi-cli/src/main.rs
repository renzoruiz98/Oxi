mod cli;
mod prompt;

use anyhow::{Context, bail};
use clap::Parser;

use crate::cli::{Cli, Command};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Changed process-wide so every tool resolves relative paths from here
    if let Some(dir) = &cli.cwd {
        std::env::set_current_dir(dir)
            .with_context(|| format!("cannot use {} as the working directory", dir.display()))?;
    }

    if cli.verbose {
        eprintln!(
            "model={:?} provider={:?} cwd={}",
            cli.model,
            cli.provider,
            std::env::current_dir()?.display()
        );
    }

    match cli.command {
        Command::Run { prompt } => {
            let prompt = prompt::resolve(prompt)?;
            // Placeholder until the agent loop (#9) exists: echo what would be sent
            println!("{prompt}");
            Ok(())
        }
        Command::Chat => bail!("interactive chat is not available yet; it arrives with the TUI"),
    }
}
