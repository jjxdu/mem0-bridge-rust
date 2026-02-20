//! Configuration management

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub ollama_url: String,
    pub embed_model: String,
    pub llm_model: String,
    pub qdrant_url: String,
    pub collection: String,
    pub user_id: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ollama_url: "http://localhost:11434".to_string(),
            embed_model: "qwen3-embedding".to_string(),
            llm_model: "qwen2.5:3b".to_string(),
            qdrant_url: "http://localhost:6333".to_string(),
            collection: "mem0_memories".to_string(),
            user_id: "openclaw".to_string(),
        }
    }
}

impl Config {
    /// Load configuration from file or use defaults
    pub fn load() -> Result<Self> {
        let config_paths = vec![
            "/root/.openclaw/mem0/config.json",
            "/etc/mem0/config.json",
            "./config.json",
        ];
        
        for path in &config_paths {
            if Path::new(path).exists() {
                log::info!("Loading config from {}", path);
                let content = std::fs::read_to_string(path)
                    .with_context(|| format!("Failed to read {}", path))?;
                    
                // Try new format first
                if let Ok(config) = serde_json::from_str::<ConfigFile>(&content) {
                    let mut cfg = Config::default();
                    if let Some(embedding) = config.embedding {
                        if let Some(model) = embedding.model {
                            cfg.embed_model = model;
                        }
                    }
                    if let Some(llm) = config.llm {
                        if let Some(model) = llm.model {
                            cfg.llm_model = model;
                        }
                    }
                    if let Some(qdrant) = config.qdrant {
                        let port = qdrant.port.unwrap_or(6333);
                        cfg.qdrant_url = format!("http://{}:{}", 
                            qdrant.host.unwrap_or_else(|| "localhost".to_string()),
                            port
                        );
                    }
                    if let Some(user_id) = config.user_id {
                        cfg.user_id = user_id;
                    }
                    log::info!("Config loaded: embed_model={}", cfg.embed_model);
                    return Ok(cfg);
                }
                
                // Try legacy format
                if let Ok(cfg) = serde_json::from_str::<Config>(&content) {
                    log::info!("Config loaded (legacy format): embed_model={}", cfg.embed_model);
                    return Ok(cfg);
                }
            }
        }
        
        log::info!("No config file found, using defaults");
        Ok(Config::default())
    }
    
    /// Load configuration from a specific path (for testing)
    #[cfg(test)]
    pub fn load_from(path: &str) -> Result<Self> {
        if !Path::new(path).exists() {
            anyhow::bail!("Config file not found: {}", path);
        }
        
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read {}", path))?;
        
        if let Ok(config) = serde_json::from_str::<ConfigFile>(&content) {
            let mut cfg = Config::default();
            if let Some(embedding) = config.embedding {
                if let Some(model) = embedding.model {
                    cfg.embed_model = model;
                }
            }
            if let Some(llm) = config.llm {
                if let Some(model) = llm.model {
                    cfg.llm_model = model;
                }
            }
            if let Some(qdrant) = config.qdrant {
                let port = qdrant.port.unwrap_or(6333);
                cfg.qdrant_url = format!("http://{}:{}", 
                    qdrant.host.unwrap_or_else(|| "localhost".to_string()),
                    port
                );
            }
            if let Some(user_id) = config.user_id {
                cfg.user_id = user_id;
            }
            return Ok(cfg);
        }
        
        if let Ok(cfg) = serde_json::from_str::<Config>(&content) {
            return Ok(cfg);
        }
        
        anyhow::bail!("Invalid config format")
    }
}

#[derive(Debug, Deserialize)]
struct ConfigFile {
    embedding: Option<EmbeddingConfig>,
    llm: Option<LLMConfig>,
    qdrant: Option<QdrantConfig>,
    user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EmbeddingConfig {
    model: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LLMConfig {
    model: Option<String>,
}

#[derive(Debug, Deserialize)]
struct QdrantConfig {
    host: Option<String>,
    port: Option<u16>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    
    #[test]
    fn test_default_config() {
        let cfg = Config::default();
        assert_eq!(cfg.ollama_url, "http://localhost:11434");
        assert_eq!(cfg.embed_model, "qwen3-embedding");
        assert_eq!(cfg.llm_model, "qwen2.5:3b");
        assert_eq!(cfg.qdrant_url, "http://localhost:6333");
        assert_eq!(cfg.collection, "mem0_memories");
        assert_eq!(cfg.user_id, "openclaw");
    }
    
    #[test]
    fn test_load_new_format() {
        let mut file = NamedTempFile::new().unwrap();
        let json = r#"{
            "embedding": { "model": "mxbai-embed-large" },
            "llm": { "model": "llama3:8b" },
            "qdrant": { "host": "192.168.1.100", "port": 6334 },
            "user_id": "testuser"
        }"#;
        file.write_all(json.as_bytes()).unwrap();
        
        let cfg = Config::load_from(file.path().to_str().unwrap()).unwrap();
        assert_eq!(cfg.embed_model, "mxbai-embed-large");
        assert_eq!(cfg.llm_model, "llama3:8b");
        assert_eq!(cfg.qdrant_url, "http://192.168.1.100:6334");
        assert_eq!(cfg.user_id, "testuser");
    }
    
    #[test]
    fn test_load_legacy_format() {
        let mut file = NamedTempFile::new().unwrap();
        let json = r#"{
            "ollama_url": "http://ollama:11434",
            "embed_model": "nomic-embed",
            "llm_model": "mistral",
            "qdrant_url": "http://qdrant:6333",
            "collection": "test_collection",
            "user_id": "legacy"
        }"#;
        file.write_all(json.as_bytes()).unwrap();
        
        let cfg = Config::load_from(file.path().to_str().unwrap()).unwrap();
        assert_eq!(cfg.ollama_url, "http://ollama:11434");
        assert_eq!(cfg.embed_model, "nomic-embed");
        assert_eq!(cfg.collection, "test_collection");
    }
    
    #[test]
    fn test_load_invalid_path() {
        let result = Config::load_from("/nonexistent/path.json");
        assert!(result.is_err());
    }
}
