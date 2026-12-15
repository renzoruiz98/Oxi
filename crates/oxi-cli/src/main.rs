use clap::Parser;

#[derive(Parser)]
#[command(
    name = "oxi",
    version,
    about = "A fast, lightweight coding agent for the terminal"
)]
struct Cli {}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Parsing handles --help and --version and exits; subcommands arrive with the CLI ticket
    let _cli = Cli::parse();
    Ok(())
}
