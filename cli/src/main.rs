#[path = "../commands/mod.rs"]
mod commands;

#[path = "../config/mod.rs"]
mod config;

#[path = "../output/mod.rs"]
mod output;

use clap::{Parser, Subcommand};
use output::OutputFormat;

#[derive(Parser, Debug)]
#[command(
    name = "senti-cli",
    version = "2.0.0",
    about = "Senti Developer Platform CLI"
)]
struct Cli {
    /// Output results in structured JSON format instead of human-readable text
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Log in to the Senti Developer Platform
    Login(commands::login::LoginArgs),

    /// Deploy a plugin to the Senti platform
    DeployPlugin(commands::deploy_plugin::DeployArgs),

    /// Validate a plugin manifest locally and optionally run diagnostics
    TestPlugin(commands::test_plugin::TestArgs),

    /// Show current developer profile, api usage, and plugin status
    Status(commands::status::StatusArgs),
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let format = if cli.json {
        OutputFormat::Json
    } else {
        OutputFormat::Text
    };

    let formatter = output::Formatter::new(format);

    let result: Result<(), Box<dyn std::error::Error>> = match cli.command {
        Commands::Login(args) => commands::login::run(args, format).await,
        Commands::DeployPlugin(args) => commands::deploy_plugin::run(args, format).await,
        Commands::TestPlugin(args) => commands::test_plugin::run(args, format).await,
        Commands::Status(args) => commands::status::run(args, format).await,
    };

    if let Err(e) = result {
        formatter.print_error("Command failed", Some(&e.to_string()));
        std::process::exit(1);
    }
}
