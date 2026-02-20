//! Qdrant API client

use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::models::{QdrantPoint, SearchRequest, SearchResult};

pub struct QdrantClient {
    base_url: String,
    collection: String,
    client: Client,
}

#[derive(Deserialize)]
struct CollectionInfo {
    result: CollectionResult,
}

#[derive(Deserialize)]
struct CollectionResult {
    points_count: u64,
    status: String,
}

#[derive(Serialize)]
struct UpsertRequest {
    points: Vec<QdrantPoint>,
}

#[derive(Deserialize)]
struct SearchResponse {
    result: Vec<SearchResult>,
}

#[derive(Serialize)]
struct ScrollRequest {
    limit: u64,
    with_payload: bool,
    with_vector: bool,
}

#[derive(Deserialize)]
struct ScrollResponse {
    result: ScrollResult,
}

#[derive(Deserialize)]
struct ScrollResult {
    points: Vec<ScrollPoint>,
}

#[derive(Deserialize)]
pub struct ScrollPoint {
    pub id: i64,
    pub payload: serde_json::Value,
}

impl QdrantClient {
    pub fn new(base_url: &str, collection: &str) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("Failed to create HTTP client - TLS init error");
        
        Self {
            base_url: base_url.to_string(),
            collection: collection.to_string(),
            client,
        }
    }
    
    /// Upsert points with retry
    pub async fn upsert(&self, points: Vec<QdrantPoint>) -> Result<()> {
        let mut retries = 3;
        let mut delay = Duration::from_millis(100);
        
        loop {
            match self.upsert_once(&points).await {
                Ok(()) => return Ok(()),
                Err(e) if retries > 0 => {
                    log::warn!("Upsert failed, retrying in {:?}: {}", delay, e);
                    tokio::time::sleep(delay).await;
                    delay *= 2;
                    retries -= 1;
                }
                Err(e) => return Err(e.context("Upsert failed after retries")),
            }
        }
    }
    
    async fn upsert_once(&self, points: &[QdrantPoint]) -> Result<()> {
        let url = format!(
            "{}/collections/{}/points",
            self.base_url, self.collection
        );
        
        let req = UpsertRequest {
            points: points.to_vec(),
        };
        
        self.client
            .put(&url)
            .json(&req)
            .send()
            .await
            .context("Failed to send upsert request")?;
        
        log::debug!("Upserted {} points", points.len());
        Ok(())
    }
    
    /// Search similar vectors
    pub async fn search(&self, req: SearchRequest) -> Result<Vec<SearchResult>> {
        let url = format!(
            "{}/collections/{}/points/search",
            self.base_url, self.collection
        );
        
        let resp = self.client
            .post(&url)
            .json(&req)
            .send()
            .await
            .context("Failed to send search request")?;
        
        let result: SearchResponse = resp
            .json()
            .await
            .context("Failed to parse search response")?;
        
        log::debug!("Found {} results", result.result.len());
        Ok(result.result)
    }
    
    /// Get collection info
    pub async fn get_info(&self) -> Result<(u64, String)> {
        let url = format!(
            "{}/collections/{}",
            self.base_url, self.collection
        );
        
        let resp = self.client
            .get(&url)
            .send()
            .await
            .context("Failed to get collection info")?;
        
        let info: CollectionInfo = resp
            .json()
            .await
            .context("Failed to parse collection info")?;
        
        Ok((info.result.points_count, info.result.status))
    }
    
    /// Scroll through all points
    pub async fn scroll_all(&self) -> Result<Vec<ScrollPoint>> {
        let url = format!(
            "{}/collections/{}/points/scroll",
            self.base_url, self.collection
        );
        
        let req = ScrollRequest {
            limit: 1000,
            with_payload: true,
            with_vector: false,
        };
        
        let resp = self.client
            .post(&url)
            .json(&req)
            .send()
            .await
            .context("Failed to scroll points")?;
        
        let result: ScrollResponse = resp
            .json()
            .await
            .context("Failed to parse scroll response")?;
        
        Ok(result.result.points)
    }
    
    /// Update payload (for tags)
    pub async fn update_payload(&self, point_id: i64, payload: serde_json::Value) -> Result<()> {
        let url = format!(
            "{}/collections/{}/points/payload",
            self.base_url, self.collection
        );
        
        #[derive(Serialize)]
        struct PayloadRequest {
            payload: serde_json::Value,
            points: Vec<i64>,
        }
        
        let req = PayloadRequest {
            payload,
            points: vec![point_id],
        };
        
        self.client
            .post(&url)
            .json(&req)
            .send()
            .await
            .context("Failed to update payload")?;
        
        Ok(())
    }
    
    /// Test connection
    pub async fn test_connection(&self) -> Result<()> {
        let url = format!("{}/collections", self.base_url);
        self.client
            .get(&url)
            .send()
            .await
            .context("Failed to connect to Qdrant")?;
        Ok(())
    }
    
    /// Delete a point by ID
    pub async fn delete_point(&self, point_id: i64) -> Result<()> {
        let url = format!(
            "{}/collections/{}/points/delete",
            self.base_url, self.collection
        );
        
        #[derive(Serialize)]
        struct DeleteRequest {
            points: Vec<i64>,
        }
        
        let req = DeleteRequest {
            points: vec![point_id],
        };
        
        self.client
            .post(&url)
            .json(&req)
            .send()
            .await
            .context("Failed to delete point")?;
        
        log::debug!("Deleted point {}", point_id);
        Ok(())
    }
    
    /// Get a point by ID
    pub async fn get_point(&self, point_id: i64) -> Result<crate::models::SearchResult> {
        let url = format!(
            "{}/collections/{}/points/{}",
            self.base_url, self.collection, point_id
        );

        #[derive(Deserialize)]
        struct GetResponse {
            result: Option<crate::models::SearchResult>,
            status: Option<serde_json::Value>,
        }

        let resp = self.client
            .get(&url)
            .send()
            .await
            .context("Failed to get point")?;

        let response: GetResponse = resp
            .json()
            .await
            .context("Failed to parse get response")?;

        // 檢查是否有錯誤
        if let Some(status) = response.status {
            if let Some(error) = status.get("error") {
                anyhow::bail!("Memory not found: {}", error);
            }
        }

        // 返回結果
        response.result.ok_or_else(|| anyhow::anyhow!("Memory not found"))
    }
}
