use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "oxi",
    version,
    about = "A fast, lightweight coding agent for the terminal"
)]
pub struct Cli {
    /// Model to use, overriding the configured default
    #[arg(long, global = true)]
    pub model: Option<String>,

    /// Provider to use, overriding the configured default
    #[arg(long, global = true)]
    pub provider: Option<String>,

    /// Log at debug level (OXI_LOG takes precedence)
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Run as if oxi was started in this directory
    #[arg(long, global = true, value_name = "DIR")]
    pub cwd: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Run a single prompt non-interactively and print the result
    Run {
        /// Prompt to send; read from stdin when omitted
        prompt: Option<String>,
    },
    /// Start an interactive chat session
    Chat,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("oxi").chain(args.iter().copied()))
    }

    #[test]
    fn run_accepts_an_optional_prompt() {
        let cli = parse(&["run", "hello"]).unwrap();
        assert!(matches!(cli.command, Command::Run { prompt: Some(p) } if p == "hello"));

        let cli = parse(&["run"]).unwrap();
        assert!(matches!(cli.command, Command::Run { prompt: None }));
    }

    #[test]
    fn global_flags_work_before_and_after_the_subcommand() {
        let cli = parse(&["--model", "m1", "run", "hi", "--provider", "p1", "-v"]).unwrap();
        assert_eq!(cli.model.as_deref(), Some("m1"));
        assert_eq!(cli.provider.as_deref(), Some("p1"));
        assert!(cli.verbose);
    }

    #[test]
    fn a_subcommand_is_required() {
        assert!(parse(&[]).is_err());
    }
}
