//! CLI module - Command definitions using clap

mod commands;

pub use commands::*;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "mem0-bridge")]
#[command(about = "Memory bridge with Ollama + Qdrant", long_about = None)]
#[command(version = "0.1.0")]
pub struct Cli {
    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,
    
    /// Output in JSON format
    #[arg(short, long, global = true)]
    pub json: bool,
    
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Check system status
    Status,
    
    /// Add a memory
    Add {
        /// Text content to add (use quotes for multi-word text)
        text: String,
        
        /// Tags for the memory (comma-separated or multiple -t)
        #[arg(short, long = "tag", value_name = "TAG")]
        tags: Vec<String>,
    },
    
    /// Search memories
    Search {
        /// Search query (use quotes for multi-word queries)
        query: String,
        
        /// Filter by tags (multiple -t allowed)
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
    
    /// Delete a memory by ID
    Delete {
        /// Memory ID to delete
        id: i64,
    },
    
    /// Show memory details by ID
    Get {
        /// Memory ID to retrieve
        id: i64,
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
