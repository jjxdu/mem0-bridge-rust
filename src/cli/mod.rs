//! CLI module - Command definitions using clap

mod commands;

pub use commands::*;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "mem0-bridge")]
#[command(about = "Memory bridge with Ollama + Qdrant", long_about = None)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Check system status
    Status,
    
    /// Add a memory
    Add {
        /// Text content to add
        text: String,
        
        /// Tags for the memory (comma-separated or multiple -t)
        #[arg(short, long = "tag", value_name = "TAG")]
        tags: Vec<String>,
    },
    
    /// Search memories
    Search {
        /// Search query
        query: String,
        
        /// Filter by tags
        #[arg(short, long = "tag", value_name = "TAG")]
        tags: Vec<String>,
        
        /// Maximum number of results
        #[arg(short, long, default_value = "5")]
        limit: usize,
    },
    
    /// Sync MEMORY.md files
    Sync,
    
    /// Tag management
    Tags {
        #[command(subcommand)]
        command: TagCommands,
    },
}

#[derive(Subcommand)]
pub enum TagCommands {
    /// List all tags
    List,
    
    /// Show tag statistics
    Stats,
    
    /// Clean up incorrect tags
    Clean,
}
