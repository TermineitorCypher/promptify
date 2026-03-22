use clap::Parser;
use promptify::cli::{execute_command, Cli};
use std::process;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    // Setup logging
    if let Some(level) = &cli.log_level {
        std::env::set_var("RUST_LOG", level);
    }

    env_logger::init();

    // Execute command
    if let Err(err) = execute_command(cli).await {
        eprintln!("Error: {}", err);
        process::exit(1);
    }
}
