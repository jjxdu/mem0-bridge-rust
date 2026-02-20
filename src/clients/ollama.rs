//! Ollama API client

use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub struct OllamaClient {
    base_url: String,
    client: Client,
}

#[derive(Serialize)]
struct EmbedRequest {
    model: String,
    prompt: String,
}

#[derive(Deserialize)]
struct EmbedResponse {
    embedding: Vec<f64>,
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    stream: bool,
}

#[derive(Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    message: Message,
}

impl OllamaClient {
    pub fn new(base_url: &str) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client - TLS init error");
        
        Self {
            base_url: base_url.to_string(),
            client,
        }
    }
    
    /// Get embedding for text with retry
    pub async fn embed(&self, model: &str, text: &str) -> Result<Vec<f64>> {
        let mut retries = 3;
        let mut delay = Duration::from_millis(100);
        
        loop {
            match self.embed_once(model, text).await {
                Ok(embedding) => return Ok(embedding),
                Err(e) if retries > 0 => {
                    log::warn!("Embedding failed, retrying in {:?}: {}", delay, e);
                    tokio::time::sleep(delay).await;
                    delay *= 2; // Exponential backoff
                    retries -= 1;
                }
                Err(e) => return Err(e.context("Embedding failed after retries")),
            }
        }
    }
    
    async fn embed_once(&self, model: &str, text: &str) -> Result<Vec<f64>> {
        let url = format!("{}/api/embeddings", self.base_url);
        let req = EmbedRequest {
            model: model.to_string(),
            prompt: text.to_string(),
        };
        
        let resp = self.client
            .post(&url)
            .json(&req)
            .send()
            .await
            .context("Failed to send embedding request")?;
        
        let result: EmbedResponse = resp
            .json()
            .await
            .context("Failed to parse embedding response")?;
        
        log::debug!("Embedding dimension: {}", result.embedding.len());
        Ok(result.embedding)
    }
    
    /// Extract facts from text using LLM
    pub async fn extract_facts(&self, model: &str, text: &str) -> Result<Vec<String>> {
        let system_prompt = r#"You are a memory extraction system. Extract key facts from the given text.
Return ONLY a JSON array of strings. No explanation, no markdown, just the array.
Example: ["User prefers dark mode", "User works in Taipei"]
IMPORTANT: Output ONLY the JSON array, nothing else."#;
        
        let user_prompt = format!("Extract facts from this text:\n\n{}", text);
        
        let req = ChatRequest {
            model: model.to_string(),
            messages: vec![
                Message { role: "system".to_string(), content: system_prompt.to_string() },
                Message { role: "user".to_string(), content: user_prompt },
            ],
            stream: false,
        };
        
        let url = format!("{}/api/chat", self.base_url);
        let resp = self.client
            .post(&url)
            .json(&req)
            .send()
            .await
            .context("Failed to send chat request")?;
        
        let result: ChatResponse = resp
            .json()
            .await
            .context("Failed to parse chat response")?;
        
        // Parse JSON array from response
        let content = result.message.content.trim();
        
        // Try to extract JSON array
        if let Ok(facts) = serde_json::from_str::<Vec<String>>(content) {
            let facts: Vec<String> = facts.into_iter().filter(|f| !f.trim().is_empty()).collect();
            if !facts.is_empty() {
                return Ok(facts);
            }
        }
        
        // Fallback: use original text as single fact
        Ok(vec![text.to_string()])
    }
    
    /// Test connection
    pub async fn test_connection(&self) -> Result<()> {
        let url = format!("{}/api/tags", self.base_url);
        self.client
            .get(&url)
            .send()
            .await
            .context("Failed to connect to Ollama")?;
        Ok(())
    }
}
