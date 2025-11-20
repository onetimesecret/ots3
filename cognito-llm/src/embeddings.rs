//! Text embedding generation module
//!
//! This module provides local text embedding generation using
//! sentence-transformers compatible models.

use crate::{Error, ModelConfig, Result};
use std::path::PathBuf;

/// Embedding model for generating text embeddings
pub struct EmbeddingModel {
    config: ModelConfig,
    dimension: usize,
    model_path: Option<PathBuf>,
}

impl EmbeddingModel {
    /// Create a new embedding model
    pub async fn new(config: &ModelConfig) -> Result<Self> {
        // In a full implementation, this would download and load the model
        // For Phase 1, we'll use a placeholder that returns random embeddings
        // This allows the system to work without requiring large model downloads

        let dimension = 384; // Standard dimension for all-MiniLM-L6-v2

        Ok(Self {
            config: config.clone(),
            dimension,
            model_path: None,
        })
    }

    /// Encode text to embedding vector
    pub async fn encode(&self, text: &str) -> Result<Vec<f32>> {
        // Phase 1: Simple hash-based deterministic embeddings
        // Phase 2: Real transformer model embeddings
        Ok(self.generate_deterministic_embedding(text))
    }

    /// Encode multiple texts to embedding vectors
    pub async fn encode_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        let mut embeddings = Vec::with_capacity(texts.len());
        for text in texts {
            embeddings.push(self.encode(text).await?);
        }
        Ok(embeddings)
    }

    /// Get the embedding dimension
    pub fn dimension(&self) -> usize {
        self.dimension
    }

    /// Generate a deterministic embedding from text (Phase 1 placeholder)
    ///
    /// This creates a simple deterministic embedding based on text content.
    /// In Phase 2, this will be replaced with real transformer model embeddings.
    fn generate_deterministic_embedding(&self, text: &str) -> Vec<f32> {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut embedding = vec![0.0; self.dimension];

        // Use word-level hashing for better semantic similarity
        let words: Vec<&str> = text.split_whitespace().collect();

        for (i, word) in words.iter().enumerate() {
            let mut hasher = DefaultHasher::new();
            word.to_lowercase().hash(&mut hasher);
            let hash = hasher.finish();

            // Distribute hash across embedding dimensions
            let offset = (hash as usize) % self.dimension;
            let weight = 1.0 / (words.len() as f32).sqrt();

            for j in 0..self.dimension {
                let idx = (offset + j) % self.dimension;
                let val = ((hash.wrapping_add(j as u64) % 1000) as f32 / 1000.0) - 0.5;
                embedding[idx] += val * weight;
            }
        }

        // Normalize
        let norm = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for val in &mut embedding {
                *val /= norm;
            }
        }

        embedding
    }
}

/// Model downloader for fetching models from HuggingFace
pub struct ModelDownloader {
    cache_dir: PathBuf,
}

impl ModelDownloader {
    /// Create a new model downloader
    pub fn new(cache_dir: PathBuf) -> Self {
        Self { cache_dir }
    }

    /// Download a model from HuggingFace
    pub async fn download(&self, repo: &str, revision: &str) -> Result<PathBuf> {
        // Ensure cache directory exists
        std::fs::create_dir_all(&self.cache_dir)?;

        // In a full implementation, this would use hf-hub to download
        // For now, we'll just return the cache path
        let model_dir = self.cache_dir.join(repo.replace('/', "_"));
        std::fs::create_dir_all(&model_dir)?;

        Ok(model_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_embedding_generation() {
        let config = ModelConfig::default();
        let model = EmbeddingModel::new(&config).await.unwrap();

        let embedding = model.encode("Hello, world!").await.unwrap();

        assert_eq!(embedding.len(), 384);

        // Embeddings should be normalized
        let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 0.01);
    }

    #[tokio::test]
    async fn test_embedding_similarity() {
        let config = ModelConfig::default();
        let model = EmbeddingModel::new(&config).await.unwrap();

        let emb1 = model.encode("machine learning").await.unwrap();
        let emb2 = model.encode("machine learning").await.unwrap();
        let emb3 = model.encode("cooking recipes").await.unwrap();

        // Same text should produce same embedding
        assert_eq!(emb1, emb2);

        // Different text should produce different embeddings
        assert_ne!(emb1, emb3);
    }

    #[tokio::test]
    async fn test_batch_encoding() {
        let config = ModelConfig::default();
        let model = EmbeddingModel::new(&config).await.unwrap();

        let texts = vec!["First text", "Second text", "Third text"];
        let embeddings = model.encode_batch(&texts).await.unwrap();

        assert_eq!(embeddings.len(), 3);
        assert_eq!(embeddings[0].len(), 384);
    }
}
