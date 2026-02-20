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

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logger
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
    
    // Parse CLI
    let cli = Cli::parse();
    
    // Load config
    let config = config::Config::load()?;
    log::debug!("Config loaded: {:?}", config);
    
    // Execute command
    match cli.command {
        Commands::Status => {
            cli::cmd_status(&config).await?;
        }
        Commands::Add { text, tags } => {
            cli::cmd_add(&config, &text, tags).await?;
        }
        Commands::Search { query, tags, limit } => {
            cli::cmd_search(&config, &query, tags, limit).await?;
        }
        Commands::Sync => {
            cli::cmd_sync(&config).await?;
        }
        Commands::Tags { command } => {
            cli::cmd_tags(&config, command).await?;
        }
    }
    
    Ok(())
}
