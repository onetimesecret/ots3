//! Cognito Core - Privacy-First Personal Knowledge Graph
//!
//! This crate provides the foundational components for building a local-first,
//! AI-powered personal knowledge management system.
//!
//! # Architecture
//!
//! - **Graph Database**: Relationship mapping and traversal
//! - **Vector Store**: Semantic similarity search
//! - **Encryption**: ChaCha20-Poly1305 at-rest encryption
//! - **Entity System**: Automatic concept extraction and linking
//!
//! # Privacy Guarantees
//!
//! - All processing happens locally
//! - No telemetry or analytics
//! - User-controlled encryption keys
//! - Optional P2P sync with end-to-end encryption

pub mod crypto;
pub mod entity;
pub mod graph;
pub mod storage;
pub mod vector;

pub use anyhow::{anyhow, Context, Error, Result};
pub use uuid::Uuid;

/// Core types and traits
pub mod prelude {
    pub use crate::crypto::{CryptoEngine, EncryptedData};
    pub use crate::entity::{Entity, EntityType};
    pub use crate::graph::{Edge, Graph, Node, NodeId};
    pub use crate::storage::{ContentStore, Storage};
    pub use crate::vector::{Embedding, VectorStore};
    pub use crate::{Error, Result};
}

/// Configuration for the Cognito engine
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CognitoConfig {
    /// Path to the data directory
    pub data_dir: std::path::PathBuf,

    /// Enable encryption at rest
    pub enable_encryption: bool,

    /// Vector dimension for embeddings (default: 384 for sentence-transformers)
    pub vector_dimension: usize,

    /// Privacy settings
    pub privacy: PrivacyConfig,
}

/// Privacy configuration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PrivacyConfig {
    /// Disable all telemetry
    pub telemetry: bool,

    /// Disable crash reports
    pub crash_reports: bool,

    /// Model download policy
    pub model_downloads: ModelDownloadPolicy,

    /// Sync protocol
    pub sync_protocol: SyncProtocol,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelDownloadPolicy {
    LocalCacheOnly,
    AllowDownload,
    Disabled,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncProtocol {
    Disabled,
    P2PEncrypted,
}

impl Default for CognitoConfig {
    fn default() -> Self {
        Self {
            data_dir: std::path::PathBuf::from("./cognito-data"),
            enable_encryption: true,
            vector_dimension: 384,
            privacy: PrivacyConfig::default(),
        }
    }
}

impl Default for PrivacyConfig {
    fn default() -> Self {
        Self {
            telemetry: false,
            crash_reports: false,
            model_downloads: ModelDownloadPolicy::LocalCacheOnly,
            sync_protocol: SyncProtocol::Disabled,
        }
    }
}

/// Main Cognito engine
pub struct CognitoEngine {
    config: CognitoConfig,
    graph: graph::Graph,
    vector_store: vector::VectorStore,
    content_store: storage::ContentStore,
    crypto: Option<crypto::CryptoEngine>,
}

impl CognitoEngine {
    /// Create a new Cognito engine with the given configuration
    pub fn new(config: CognitoConfig) -> Result<Self> {
        // Ensure data directory exists
        std::fs::create_dir_all(&config.data_dir)?;

        let crypto = if config.enable_encryption {
            Some(crypto::CryptoEngine::new()?)
        } else {
            None
        };

        let graph = graph::Graph::new(&config.data_dir.join("graph.db"))?;
        let vector_store = vector::VectorStore::new(
            &config.data_dir.join("vectors.db"),
            config.vector_dimension,
        )?;
        let content_store = storage::ContentStore::new(&config.data_dir.join("content.db"))?;

        Ok(Self {
            config,
            graph,
            vector_store,
            content_store,
            crypto,
        })
    }

    /// Get a reference to the graph
    pub fn graph(&self) -> &graph::Graph {
        &self.graph
    }

    /// Get a mutable reference to the graph
    pub fn graph_mut(&mut self) -> &mut graph::Graph {
        &mut self.graph
    }

    /// Get a reference to the vector store
    pub fn vector_store(&self) -> &vector::VectorStore {
        &self.vector_store
    }

    /// Get a mutable reference to the vector store
    pub fn vector_store_mut(&mut self) -> &mut vector::VectorStore {
        &mut self.vector_store
    }

    /// Get a reference to the content store
    pub fn content_store(&self) -> &storage::ContentStore {
        &self.content_store
    }

    /// Get a mutable reference to the content store
    pub fn content_store_mut(&mut self) -> &mut storage::ContentStore {
        &mut self.content_store
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = CognitoConfig::default();
        assert_eq!(config.vector_dimension, 384);
        assert!(config.enable_encryption);
        assert!(!config.privacy.telemetry);
    }
}
