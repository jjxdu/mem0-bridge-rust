//! Command implementations

use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::cli::{Commands, TagCommands};
use crate::clients::{OllamaClient, QdrantClient};
use crate::config::Config;
use crate::models::{Memory, MemoryPayload, QdrantPoint, SearchCondition, SearchFilter, SearchRequest, MatchValue, SearchResult};

const MAX_TEXT_LENGTH: usize = 5000;  // 降低到 5000，避免 Ollama 超時
const MAX_TAG_LENGTH: usize = 100;
const MAX_TAGS: usize = 20;

#[derive(Serialize)]
struct JsonResponse<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

fn validate_input(text: &str, tags: &[String]) -> Result<()> {
    if text.trim().is_empty() {
        anyhow::bail!("Text cannot be empty");
    }
    if text.len() > MAX_TEXT_LENGTH {
        anyhow::bail!("Text too long (max {} characters)", MAX_TEXT_LENGTH);
    }
    for tag in tags {
        if tag.len() > MAX_TAG_LENGTH {
            anyhow::bail!("Tag too long: {} (max {} characters)", tag, MAX_TAG_LENGTH);
        }
        if tag.contains(|c: char| c.is_whitespace()) {
            anyhow::bail!("Tag cannot contain whitespace: {}", tag);
        }
    }
    if tags.len() > MAX_TAGS {
        anyhow::bail!("Too many tags (max {})", MAX_TAGS);
    }
    Ok(())
}

fn print_json<T: Serialize>(data: T) {
    if let Ok(json) = serde_json::to_string_pretty(&data) {
        println!("{}", json);
    }
}

fn print_progress(msg: &str, verbose: bool) {
    if verbose {
        print!("{}... ", msg);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }
}

fn finish_progress(success: bool, verbose: bool) {
    if verbose {
        println!("{}", if success { "✓" } else { "✗" });
    }
}

/// Check system status
pub async fn cmd_status(config: &Config, json_flag: bool) -> Result<()> {
    let ollama = OllamaClient::new(&config.ollama_url);
    let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
    
    let mut ollama_ok = false;
    let mut embed_dim: Option<usize> = None;
    let mut llm_ok = false;
    let mut qdrant_count: Option<u64> = None;
    let mut qdrant_status: Option<String> = None;
    let mut error_msg: Option<String> = None;
    
    print_progress("Testing Ollama embedding", json_flag);
    match ollama.embed(&config.embed_model, "test").await {
        Ok(emb) => {
            embed_dim = Some(emb.len());
            ollama_ok = true;
            finish_progress(true, json_flag);
        }
        Err(e) => {
            finish_progress(false, json_flag);
            error_msg = Some(format!("Ollama embedding: {}", e));
        }
    }
    
    print_progress("Testing Ollama LLM", json_flag);
    match ollama.extract_facts(&config.llm_model, "test").await {
        Ok(_) => {
            llm_ok = true;
            finish_progress(true, json_flag);
        }
        Err(e) => {
            finish_progress(false, json_flag);
            if error_msg.is_some() {
                error_msg = Some(format!("{}; Ollama LLM: {}", error_msg.unwrap(), e));
            } else {
                error_msg = Some(format!("Ollama LLM: {}", e));
            }
        }
    }
    
    print_progress("Testing Qdrant", json_flag);
    match qdrant.get_info().await {
        Ok((count, status)) => {
            qdrant_count = Some(count);
            qdrant_status = Some(status);
            finish_progress(true, json_flag);
        }
        Err(e) => {
            finish_progress(false, json_flag);
            if error_msg.is_some() {
                error_msg = Some(format!("{}; Qdrant: {}", error_msg.unwrap(), e));
            } else {
                error_msg = Some(format!("Qdrant: {}", e));
            }
        }
    }
    
    if json_flag {
        #[derive(Serialize)]
        struct StatusData {
            ollama_embedding: bool,
            ollama_embedding_dim: Option<usize>,
            ollama_llm: bool,
            qdrant: bool,
            qdrant_memories: Option<u64>,
            qdrant_status: Option<String>,
        }
        
        let data = StatusData {
            ollama_embedding: ollama_ok,
            ollama_embedding_dim: embed_dim,
            ollama_llm: llm_ok,
            qdrant: qdrant_count.is_some(),
            qdrant_memories: qdrant_count,
            qdrant_status,
        };
        
        let resp = JsonResponse {
            success: ollama_ok && llm_ok && qdrant_count.is_some(),
            data: Some(data),
            error: error_msg,
        };
        print_json(resp);
    } else {
        println!("\nmem0 Bridge Status (Rust)");
        println!("----------------------------");
        println!("Ollama Embedding: {} {}", 
            if ollama_ok { "✓" } else { "✗" },
            embed_dim.map(|d| format!("(dim={})", d)).unwrap_or_default()
        );
        println!("Ollama LLM: {}", if llm_ok { "✓" } else { "✗" });
        println!("Qdrant: {} {}", 
            if qdrant_count.is_some() { "✓" } else { "✗" },
            qdrant_count.map(|c| format!("({} memories)", c)).unwrap_or_default()
        );
        
        if let Some(status) = qdrant_status {
            println!("Status: {}", status);
        }
        
        if let Some(e) = error_msg {
            println!("\nErrors: {}", e);
        }
    }
    
    Ok(())
}

/// Add a memory
pub async fn cmd_add(config: &Config, text: &str, tags: Vec<String>, json_flag: bool) -> Result<()> {
    validate_input(text, &tags)?;
    
    log::info!("Adding memory ({} chars)...", text.len());
    print_progress("Extracting facts", json_flag);
    
    let ollama = OllamaClient::new(&config.ollama_url);
    let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
    
    let facts = ollama.extract_facts(&config.llm_model, text).await?;
    finish_progress(true, json_flag);
    
    log::info!("Extracted {} fact(s)", facts.len());
    for (i, fact) in facts.iter().enumerate() {
        log::debug!("  [{}] {}", i + 1, fact);
    }
    
    print_progress("Generating embedding", json_flag);
    let facts_text = facts.join("\n");
    let vector = ollama.embed(&config.embed_model, &facts_text).await?;
    finish_progress(true, json_flag);
    
    let memory = Memory::new(
        text.to_string(),
        facts,
        tags.clone(),
        config.user_id.clone(),
    );
    
    print_progress("Saving to Qdrant", json_flag);
    let point = QdrantPoint {
        id: memory.id,
        vector,
        payload: MemoryPayload::from(memory.clone()),
    };
    
    qdrant.upsert(vec![point]).await?;
    finish_progress(true, json_flag);
    
    if json_flag {
        #[derive(Serialize)]
        struct AddData {
            id: i64,
            facts_count: usize,
            tags: Vec<String>,
        }
        
        let resp = JsonResponse {
            success: true,
            data: Some(AddData {
                id: memory.id,
                facts_count: memory.facts.len(),
                tags,
            }),
            error: None,
        };
        print_json(resp);
    } else {
        println!("✓ Memory added (id: {})", format!("{}", memory.id).chars().take(8).collect::<String>());
        println!("  Facts: {} extracted", memory.facts.len());
        if !memory.tags.is_empty() {
            println!("  Tags: {:?}", memory.tags);
        }
    }
    
    Ok(())
}

/// Search memories
pub async fn cmd_search(config: &Config, query: &str, tags: Vec<String>, limit: usize, json_flag: bool) -> Result<()> {
    if query.trim().is_empty() {
        anyhow::bail!("Query cannot be empty");
    }
    
    let tag_info = if !tags.is_empty() {
        format!(" (tags: {})", tags.join(", "))
    } else {
        String::new()
    };
    log::info!("Searching: {}{}", query, tag_info);
    
    let ollama = OllamaClient::new(&config.ollama_url);
    let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
    
    print_progress("Generating embedding", json_flag);
    let vector = ollama.embed(&config.embed_model, query).await?;
    finish_progress(true, json_flag);
    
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
    
    print_progress("Searching", json_flag);
    let results = qdrant.search(req).await?;
    finish_progress(true, json_flag);
    
    if json_flag {
        #[derive(Serialize)]
        struct SearchData {
            query: String,
            results: Vec<SearchResult>,
        }
        
        let resp = JsonResponse {
            success: true,
            data: Some(SearchData {
                query: query.to_string(),
                results,
            }),
            error: None,
        };
        print_json(resp);
    } else {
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
    }
    
    Ok(())
}

/// Sync MEMORY.md files
pub async fn cmd_sync(config: &Config, json_flag: bool) -> Result<()> {
    log::info!("Syncing memories...");
    
    let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
    let workspaces = vec![
        format!("{}/.openclaw/workspace", home),
        format!("{}/.openclaw/workspace-coder", home),
    ];
    
    let ollama = OllamaClient::new(&config.ollama_url);
    let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
    
    let mut total = 0;
    let mut failed = 0;
    
    for ws in workspaces {
        let memory_file = format!("{}/MEMORY.md", ws);
        if !std::path::Path::new(&memory_file).exists() {
            log::debug!("Skipping {} (not found)", memory_file);
            continue;
        }
        
        log::info!("Processing {}", memory_file);
        
        let content = std::fs::read_to_string(&memory_file)
            .context("Failed to read MEMORY.md")?;
        
        for (idx, section) in content.split("\n## ").enumerate() {
            let text = section.trim();
            if text.is_empty() {
                continue;
            }
            
            let text = if text.len() > 2000 {
                &text[..2000]
            } else {
                text
            };
            
            let facts = match ollama.extract_facts(&config.llm_model, text).await {
                Ok(f) => f,
                Err(e) => {
                    log::warn!("Failed to extract facts from section {}: {}", idx, e);
                    failed += 1;
                    continue;
                }
            };
            
            let facts_text = facts.join("\n");
            let vector = match ollama.embed(&config.embed_model, &facts_text).await {
                Ok(v) => v,
                Err(e) => {
                    log::warn!("Failed to get embedding for section {}: {}", idx, e);
                    failed += 1;
                    continue;
                }
            };
            
            let mut memory = Memory::new(
                text.to_string(),
                facts,
                vec![],
                config.user_id.clone(),
            );
            memory.source = Some(memory_file.clone());
            
            let point = QdrantPoint {
                id: memory.id,
                vector,
                payload: MemoryPayload::from(memory),
            };
            
            if qdrant.upsert(vec![point]).await.is_ok() {
                total += 1;
            } else {
                failed += 1;
            }
        }
    }
    
    if json_flag {
        #[derive(Serialize)]
        struct SyncData {
            synced: usize,
            failed: usize,
        }
        
        let resp = JsonResponse {
            success: failed == 0,
            data: Some(SyncData { synced: total, failed }),
            error: if failed > 0 { Some(format!("{} operations failed", failed)) } else { None },
        };
        print_json(resp);
    } else {
        println!("✓ Synced {} memories", total);
        if failed > 0 {
            println!("⚠ {} operations failed", failed);
        }
    }
    Ok(())
}

/// Tag management
pub async fn cmd_tags(config: &Config, command: TagCommands, json_flag: bool) -> Result<()> {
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
            
            if json_flag {
                let resp = JsonResponse {
                    success: true,
                    data: Some(tags),
                    error: None,
                };
                print_json(resp);
            } else {
                println!("\nAvailable tags:\n");
                for tag in &tags {
                    println!("  • {}", tag);
                }
                println!("\nTotal: {} tags", tags.len());
            }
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
            
            if json_flag {
                let resp = JsonResponse {
                    success: true,
                    data: Some(stats),
                    error: None,
                };
                print_json(resp);
            } else {
                println!("\nTag statistics:\n");
                println!("{:15} {:>10}", "Tag", "Count");
                println!("{}", "-".repeat(27));
                for (tag, count) in stats {
                    println!("{:15} {:>10}", tag, count);
                }
            }
        }
        
        TagCommands::Clean => {
            let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
            let points = qdrant.scroll_all().await?;
            
            let common_mistakes = ["tag", "tags", "null", "undefined", ""];
            let mut cleaned = 0;
            
            for point in points {
                if let Some(payload_tags) = point.payload.get("tags") {
                    if let Some(tag_array) = payload_tags.as_array() {
                        let cleaned_tags: Vec<String> = tag_array
                            .iter()
                            .filter_map(|t| t.as_str())
                            .filter(|t| !common_mistakes.contains(t) && !t.is_empty())
                            .map(|t| t.to_string())
                            .collect();
                        
                        if cleaned_tags.len() != tag_array.len() {
                            qdrant.update_payload(point.id, serde_json::json!({ "tags": cleaned_tags })).await?;
                            cleaned += 1;
                        }
                    }
                }
            }
            
            if json_flag {
                #[derive(Serialize)]
                struct CleanData {
                    cleaned: usize,
                }
                
                let resp = JsonResponse {
                    success: true,
                    data: Some(CleanData { cleaned }),
                    error: None,
                };
                print_json(resp);
            } else {
                println!("✓ Cleaned {} memories", cleaned);
            }
        }
    }
    
    Ok(())
}

/// Delete a memory by ID
pub async fn cmd_delete(config: &Config, id: i64, json_flag: bool) -> Result<()> {
    let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
    
    qdrant.delete_point(id).await?;
    
    if json_flag {
        #[derive(Serialize)]
        struct DeleteData {
            id: i64,
        }
        
        let resp = JsonResponse {
            success: true,
            data: Some(DeleteData { id }),
            error: None,
        };
        print_json(resp);
    } else {
        println!("✓ Memory deleted (id: {})", id);
    }
    
    Ok(())
}

/// Get memory by ID
pub async fn cmd_get(config: &Config, id: i64, json_flag: bool) -> Result<()> {
    let qdrant = QdrantClient::new(&config.qdrant_url, &config.collection);
    
    let point = qdrant.get_point(id).await?;
    
    if json_flag {
        let resp = JsonResponse {
            success: true,
            data: Some(point),
            error: None,
        };
        print_json(resp);
    } else {
        println!("Memory (id: {})", id);
        println!("-------------------");
        println!("Content: {}", point.payload.content);
        if !point.payload.facts.is_empty() {
            println!("\nFacts:");
            for f in &point.payload.facts {
                println!("  • {}", f);
            }
        }
        if !point.payload.tags.is_empty() {
            println!("\nTags: {:?}", point.payload.tags);
        }
        println!("\nCreated: {}", point.payload.created_at);
    }
    
    Ok(())
}
