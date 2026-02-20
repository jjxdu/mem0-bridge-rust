//! Command implementations

use anyhow::{Context, Result};
use chrono::Utc;
use std::collections::HashMap;

use crate::cli::{Commands, TagCommands};
use crate::clients::{OllamaClient, QdrantClient};
use crate::config::Config;
use crate::models::{Memory, MemoryPayload, QdrantPoint, SearchCondition, SearchFilter, SearchRequest, MatchValue};

/// Check system status
pub async fn cmd_status(config: &Config) -> Result<()> {
    println!("\nmem0 Bridge Status (Rust)");
    println!("----------------------------");
    
    // Test Ollama embedding
    let ollama = OllamaClient::new(&config.ollama_url);
    print!("Testing Ollama embedding... ");
    match ollama.embed(&config.embed_model, "test").await {
        Ok(emb) => println!("OK (dim={})", emb.len()),
        Err(e) => println!("FAILED ({})", e),
    }
    
    // Test Ollama LLM
    print!("Testing Ollama LLM... ");
    match ollama.extract_facts(&config.llm_model, "User likes pizza").await {
        Ok(_) => println!("OK"),
        Err(e) => println!("FAILED ({})", e),
    }
    
    // Test Qdrant
    let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
    print!("Testing Qdrant... ");
    match qdrant.get_info().await {
        Ok((count, status)) => println!("OK ({} memories, {})", count, status),
        Err(e) => println!("FAILED ({})", e),
    }
    
    Ok(())
}

/// Add a memory
pub async fn cmd_add(config: &Config, text: &str, tags: Vec<String>) -> Result<()> {
    log::info!("Adding memory ({} chars)...", text.len());
    
    let ollama = OllamaClient::new(&config.ollama_url);
    let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
    
    // Extract facts
    log::info!("Extracting facts with {}...", config.llm_model);
    let facts = ollama.extract_facts(&config.llm_model, text).await?;
    log::info!("Extracted {} fact(s)", facts.len());
    for (i, fact) in facts.iter().enumerate() {
        log::info!("  [{}] {}", i + 1, fact);
    }
    
    // Get embedding
    log::info!("Generating embedding...");
    let facts_text = facts.join("\n");
    let vector = ollama.embed(&config.embed_model, &facts_text).await?;
    
    // Create memory
    let memory = Memory::new(
        text.to_string(),
        facts,
        tags,
        config.user_id.clone(),
    );
    
    // Upsert to Qdrant
    let point = QdrantPoint {
        id: memory.id,
        vector,
        payload: MemoryPayload::from(memory.clone()),
    };
    
    qdrant.upsert(vec![point]).await?;
    
    println!("✓ Memory added (id: {})", format!("{}", memory.id).chars().take(8).collect::<String>());
    println!("  Facts: {} extracted", memory.facts.len());
    if !memory.tags.is_empty() {
        println!("  Tags: {:?}", memory.tags);
    }
    
    Ok(())
}

/// Search memories
pub async fn cmd_search(config: &Config, query: &str, tags: Vec<String>, limit: usize) -> Result<()> {
    let tag_info = if !tags.is_empty() {
        format!(" (tags: {})", tags.join(", "))
    } else {
        String::new()
    };
    log::info!("Searching: {}{}", query, tag_info);
    
    let ollama = OllamaClient::new(&config.ollama_url);
    let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
    
    // Get embedding
    let vector = ollama.embed(&config.embed_model, query).await?;
    
    // Build search request
    let filter = if !tags.is_empty() {
        let conditions: Vec<SearchCondition> = tags
            .iter()
            .map(|tag| SearchCondition {
                key: "tags".to_string(),
                r#match: MatchValue { value: tag.clone() },
            })
            .collect();
        Some(SearchFilter { must: conditions })
    } else {
        None
    };
    
    let req = SearchRequest {
        vector,
        limit,
        filter,
        with_payload: true,
    };
    
    // Search
    let results = qdrant.search(req).await?;
    
    if results.is_empty() {
        println!("No results");
        return Ok(());
    }
    
    println!("\nFound {} result(s):\n", results.len());
    
    for (i, r) in results.iter().enumerate() {
        println!("[{}] Score: {:.3}", i + 1, r.score);
        
        if !r.payload.facts.is_empty() {
            println!("    Facts:");
            for f in &r.payload.facts {
                println!("      • {}", f);
            }
        } else {
            let preview = if r.payload.content.len() > 200 {
                format!("{}...", &r.payload.content[..200])
            } else {
                r.payload.content.clone()
            };
            println!("    {}", preview);
        }
        
        if !r.payload.tags.is_empty() {
            println!("    Tags: {:?}", r.payload.tags);
        }
        println!();
    }
    
    Ok(())
}

/// Sync MEMORY.md files
pub async fn cmd_sync(config: &Config) -> Result<()> {
    log::info!("Syncing memories...");
    
    let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
    let workspaces = vec![
        format!("{}/.openclaw/workspace", home),
        format!("{}/.openclaw/workspace-coder", home),
    ];
    
    let ollama = OllamaClient::new(&config.ollama_url);
    let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
    
    let mut total = 0;
    
    for ws in workspaces {
        let memory_file = format!("{}/MEMORY.md", ws);
        if !std::path::Path::new(&memory_file).exists() {
            continue;
        }
        
        log::info!("Processing {}", memory_file);
        
        let content = std::fs::read_to_string(&memory_file)
            .context("Failed to read MEMORY.md")?;
        
        // Split by sections
        for section in content.split("\n## ") {
            let text = section.trim();
            if text.is_empty() {
                continue;
            }
            
            let text = if text.len() > 2000 {
                &text[..2000]
            } else {
                text
            };
            
            // Extract facts
            let facts = match ollama.extract_facts(&config.llm_model, text).await {
                Ok(f) => f,
                Err(_) => continue,
            };
            
            // Get embedding
            let facts_text = facts.join("\n");
            let vector = match ollama.embed(&config.embed_model, &facts_text).await {
                Ok(v) => v,
                Err(_) => continue,
            };
            
            // Create memory
            let mut memory = Memory::new(
                text.to_string(),
                facts,
                vec![],
                config.user_id.clone(),
            );
            memory.source = Some(memory_file.clone());
            
            // Upsert
            let point = QdrantPoint {
                id: memory.id,
                vector,
                payload: MemoryPayload::from(memory),
            };
            
            if qdrant.upsert(vec![point]).await.is_ok() {
                total += 1;
            }
        }
    }
    
    println!("✓ Synced {} memories", total);
    Ok(())
}

/// Tag management
pub async fn cmd_tags(config: &Config, command: TagCommands) -> Result<()> {
    match command {
        TagCommands::List => {
            let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
            let points = qdrant.scroll_all().await?;
            
            let mut tags: Vec<String> = Vec::new();
            for point in points {
                if let Some(payload_tags) = point.payload.get("tags") {
                    if let Some(tag_array) = payload_tags.as_array() {
                        for tag in tag_array {
                            if let Some(tag_str) = tag.as_str() {
                                if !tags.contains(&tag_str.to_string()) {
                                    tags.push(tag_str.to_string());
                                }
                            }
                        }
                    }
                }
            }
            
            tags.sort();
            
            println!("\nAvailable tags:\n");
            for tag in &tags {
                println!("  • {}", tag);
            }
            println!("\nTotal: {} tags", tags.len());
        }
        
        TagCommands::Stats => {
            let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
            let points = qdrant.scroll_all().await?;
            
            let mut tag_counts: HashMap<String, usize> = HashMap::new();
            
            for point in points {
                if let Some(payload_tags) = point.payload.get("tags") {
                    if let Some(tag_array) = payload_tags.as_array() {
                        for tag in tag_array {
                            if let Some(tag_str) = tag.as_str() {
                                *tag_counts.entry(tag_str.to_string()).or_insert(0) += 1;
                            }
                        }
                    }
                }
            }
            
            let mut stats: Vec<_> = tag_counts.into_iter().collect();
            stats.sort_by(|a, b| b.1.cmp(&a.1));
            
            println!("\nTag statistics:\n");
            println!("{:15} {:>10}", "Tag", "Count");
            println!("{}", "-".repeat(27));
            for (tag, count) in stats {
                println!("{:15} {:>10}", tag, count);
            }
        }
        
        TagCommands::Clean => {
            println!("Tag cleaning not implemented yet");
            println!("Use: mem0-bridge tags list");
        }
    }
    
    Ok(())
}
