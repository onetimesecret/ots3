//! Cognito LLM - Local Language Model Integration
//!
//! This crate provides local LLM integration for:
//! - Text embeddings generation
//! - Entity extraction
//! - Summarization
//! - Semantic understanding
//!
//! All processing happens locally using quantized models.

pub mod embeddings;
pub mod models;

pub use cognito_core::{Error, Result};

use serde::{Deserialize, Serialize};

/// Configuration for LLM models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    /// Model repository (e.g., "sentence-transformers/all-MiniLM-L6-v2")
    pub model_repo: String,

    /// Model revision/branch
    pub revision: String,

    /// Use quantized models for efficiency
    pub quantized: bool,

    /// Device to run on (cpu, cuda, metal)
    pub device: DeviceType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceType {
    Cpu,
    Cuda,
    Metal,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            model_repo: "sentence-transformers/all-MiniLM-L6-v2".to_string(),
            revision: "main".to_string(),
            quantized: true,
            device: DeviceType::Cpu,
        }
    }
}

/// Main LLM engine
pub struct LLMEngine {
    config: ModelConfig,
    embedder: embeddings::EmbeddingModel,
}

impl LLMEngine {
    /// Create a new LLM engine
    pub async fn new(config: ModelConfig) -> Result<Self> {
        let embedder = embeddings::EmbeddingModel::new(&config).await?;

        Ok(Self { config, embedder })
    }

    /// Generate embeddings for text
    pub async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        self.embedder.encode(text).await
    }

    /// Generate embeddings for multiple texts
    pub async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        self.embedder.encode_batch(texts).await
    }

    /// Get the embedding dimension
    pub fn embedding_dimension(&self) -> usize {
        self.embedder.dimension()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_model_config_default() {
        let config = ModelConfig::default();
        assert_eq!(
            config.model_repo,
            "sentence-transformers/all-MiniLM-L6-v2"
        );
        assert!(config.quantized);
    }
}
