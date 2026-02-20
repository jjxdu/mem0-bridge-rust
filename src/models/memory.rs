//! Memory data structures

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    pub id: i64,
    pub content: String,
    pub facts: Vec<String>,
    pub tags: Vec<String>,
    pub user_id: String,
    pub created_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

impl Memory {
    pub fn new(content: String, facts: Vec<String>, tags: Vec<String>, user_id: String) -> Self {
        Self {
            id: chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0),
            content,
            facts,
            tags,
            user_id,
            created_at: Utc::now(),
            source: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QdrantPoint {
    pub id: i64,
    pub vector: Vec<f64>,
    pub payload: MemoryPayload,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryPayload {
    pub content: String,
    #[serde(default)]
    pub facts: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

impl From<Memory> for MemoryPayload {
    fn from(mem: Memory) -> Self {
        Self {
            content: mem.content,
            facts: mem.facts,
            tags: mem.tags,
            user_id: mem.user_id,
            created_at: mem.created_at.to_rfc3339(),
            source: mem.source,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SearchResult {
    pub id: i64,
    pub score: f64,
    pub payload: MemoryPayload,
}

#[derive(Debug, Serialize)]
pub struct SearchRequest {
    pub vector: Vec<f64>,
    pub limit: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<SearchFilter>,
    pub with_payload: bool,
}

#[derive(Debug, Serialize)]
pub struct SearchFilter {
    pub must: Vec<SearchCondition>,
}

#[derive(Debug, Serialize)]
pub struct SearchCondition {
    pub key: String,
    pub r#match: MatchValue,
}

#[derive(Debug, Serialize)]
pub struct MatchValue {
    pub value: String,
}
