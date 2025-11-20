//! Model definitions and utilities
//!
//! This module contains model metadata and helper functions
//! for working with different LLM models.

use serde::{Deserialize, Serialize};

/// Metadata for a language model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelMetadata {
    pub name: String,
    pub repo: String,
    pub dimension: usize,
    pub max_tokens: usize,
    pub description: String,
}

/// Predefined models for common use cases
pub struct Models;

impl Models {
    /// Sentence transformer for general-purpose embeddings
    pub fn all_minilm_l6_v2() -> ModelMetadata {
        ModelMetadata {
            name: "all-MiniLM-L6-v2".to_string(),
            repo: "sentence-transformers/all-MiniLM-L6-v2".to_string(),
            dimension: 384,
            max_tokens: 256,
            description: "Fast and efficient sentence embeddings".to_string(),
        }
    }

    /// Larger model for better accuracy
    pub fn all_mpnet_base_v2() -> ModelMetadata {
        ModelMetadata {
            name: "all-mpnet-base-v2".to_string(),
            repo: "sentence-transformers/all-mpnet-base-v2".to_string(),
            dimension: 768,
            max_tokens: 384,
            description: "Higher quality sentence embeddings".to_string(),
        }
    }

    /// Multilingual model
    pub fn paraphrase_multilingual() -> ModelMetadata {
        ModelMetadata {
            name: "paraphrase-multilingual-MiniLM-L12-v2".to_string(),
            repo: "sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2".to_string(),
            dimension: 384,
            max_tokens: 128,
            description: "Multilingual sentence embeddings".to_string(),
        }
    }

    /// Get all available models
    pub fn all() -> Vec<ModelMetadata> {
        vec![
            Self::all_minilm_l6_v2(),
            Self::all_mpnet_base_v2(),
            Self::paraphrase_multilingual(),
        ]
    }

    /// Get a model by name
    pub fn get(name: &str) -> Option<ModelMetadata> {
        Self::all().into_iter().find(|m| m.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_metadata() {
        let model = Models::all_minilm_l6_v2();
        assert_eq!(model.name, "all-MiniLM-L6-v2");
        assert_eq!(model.dimension, 384);
    }

    #[test]
    fn test_get_model_by_name() {
        let model = Models::get("all-MiniLM-L6-v2");
        assert!(model.is_some());

        let unknown = Models::get("unknown-model");
        assert!(unknown.is_none());
    }
}
