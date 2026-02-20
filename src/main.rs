//! mem0-bridge - Memory bridge with Ollama + Qdrant
//! 
//! A robust memory management system with tag support and retry logic.

mod cli;
mod clients;
mod config;
mod models;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use env_logger::Env;

fn init_logger(verbose: bool) {
    let filter = if verbose {
        "debug"
    } else {
        "info"
    };
    env_logger::Builder::from_env(Env::default().default_filter_or(filter))
        .format_timestamp_millis()
        .init();
}

#[tokio::main]
async fn main() -> Result<()> {
    // Parse CLI
    let cli = Cli::parse();
    
    // Initialize logger with appropriate level
    init_logger(cli.verbose);
    
    // Load config
    let config = config::Config::load()?;
    log::debug!("Config loaded: {:?}", config);
    
    // Execute command
    match cli.command {
        Commands::Status => {
            cli::cmd_status(&config, cli.json).await?;
        }
        Commands::Add { text, tags } => {
            cli::cmd_add(&config, &text, tags, cli.json).await?;
        }
        Commands::Search { query, tags, limit } => {
            cli::cmd_search(&config, &query, tags, limit, cli.json).await?;
        }
        Commands::Sync => {
            cli::cmd_sync(&config, cli.json).await?;
        }
        Commands::Tags { command } => {
            cli::cmd_tags(&config, command, cli.json).await?;
        }
        Commands::Delete { id } => {
            cli::cmd_delete(&config, id, cli.json).await?;
        }
        Commands::Get { id } => {
            cli::cmd_get(&config, id, cli.json).await?;
        }
    }
    
    Ok(())
}
