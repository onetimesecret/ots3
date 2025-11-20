//! Vector store module for semantic similarity search
//!
//! This module provides vector storage and similarity search capabilities
//! using embeddings for semantic matching.

use crate::{Error, Result};
use ndarray::{Array1, ArrayView1};
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

pub type VectorId = Uuid;

/// An embedding vector with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Embedding {
    pub id: VectorId,
    pub node_id: Uuid,
    pub vector: Vec<f32>,
    pub dimension: usize,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Vector store for semantic similarity search
pub struct VectorStore {
    conn: rusqlite::Connection,
    dimension: usize,
}

impl VectorStore {
    /// Create a new vector store
    pub fn new(path: &Path, dimension: usize) -> Result<Self> {
        let conn = rusqlite::Connection::open(path)?;

        // Initialize schema
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS embeddings (
                id TEXT PRIMARY KEY,
                node_id TEXT NOT NULL,
                vector BLOB NOT NULL,
                dimension INTEGER NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_embeddings_node ON embeddings(node_id);
            "#,
        )?;

        Ok(Self { conn, dimension })
    }

    /// Store an embedding
    pub fn store(&self, node_id: Uuid, vector: Vec<f32>) -> Result<Embedding> {
        if vector.len() != self.dimension {
            return Err(anyhow::anyhow!(
                "Vector dimension mismatch: expected {}, got {}",
                self.dimension,
                vector.len()
            ));
        }

        let embedding = Embedding {
            id: Uuid::new_v4(),
            node_id,
            vector: vector.clone(),
            dimension: self.dimension,
            created_at: chrono::Utc::now(),
        };

        // Serialize vector as bytes
        let vector_bytes: Vec<u8> = vector
            .iter()
            .flat_map(|f| f.to_le_bytes())
            .collect();

        self.conn.execute(
            "INSERT INTO embeddings (id, node_id, vector, dimension, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                embedding.id.to_string(),
                embedding.node_id.to_string(),
                vector_bytes,
                self.dimension as i64,
                embedding.created_at.to_rfc3339(),
            ],
        )?;

        Ok(embedding)
    }

    /// Get an embedding by ID
    pub fn get(&self, id: VectorId) -> Result<Option<Embedding>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, node_id, vector, dimension, created_at FROM embeddings WHERE id = ?1")?;

        let result = stmt.query_row([id.to_string()], |row| {
            let vector_bytes: Vec<u8> = row.get(2)?;
            let vector = Self::deserialize_vector(&vector_bytes);

            Ok(Embedding {
                id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
                node_id: Uuid::parse_str(&row.get::<_, String>(1)?).unwrap(),
                vector,
                dimension: row.get::<_, i64>(3)? as usize,
                created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                    .unwrap()
                    .into(),
            })
        });

        match result {
            Ok(embedding) => Ok(Some(embedding)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Search for similar vectors using cosine similarity
    pub fn search(&self, query_vector: &[f32], top_k: usize) -> Result<Vec<SimilarityResult>> {
        if query_vector.len() != self.dimension {
            return Err(anyhow::anyhow!(
                "Query vector dimension mismatch: expected {}, got {}",
                self.dimension,
                query_vector.len()
            ));
        }

        let mut stmt = self
            .conn
            .prepare("SELECT id, node_id, vector FROM embeddings")?;

        let query_array = Array1::from_vec(query_vector.to_vec());
        let query_norm = Self::normalize(&query_array);

        let mut results: Vec<SimilarityResult> = stmt
            .query_map([], |row| {
                let id: String = row.get(0)?;
                let node_id: String = row.get(1)?;
                let vector_bytes: Vec<u8> = row.get(2)?;

                let vector = Self::deserialize_vector(&vector_bytes);
                let vector_array = Array1::from_vec(vector);
                let vector_norm = Self::normalize(&vector_array);

                let similarity = Self::cosine_similarity(&query_norm, &vector_norm);

                Ok(SimilarityResult {
                    id: Uuid::parse_str(&id).unwrap(),
                    node_id: Uuid::parse_str(&node_id).unwrap(),
                    similarity,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        // Sort by similarity (descending)
        results.sort_by(|a, b| b.similarity.partial_cmp(&a.similarity).unwrap());

        // Take top k
        results.truncate(top_k);

        Ok(results)
    }

    /// Get embedding by node ID
    pub fn get_by_node(&self, node_id: Uuid) -> Result<Option<Embedding>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, node_id, vector, dimension, created_at FROM embeddings WHERE node_id = ?1")?;

        let result = stmt.query_row([node_id.to_string()], |row| {
            let vector_bytes: Vec<u8> = row.get(2)?;
            let vector = Self::deserialize_vector(&vector_bytes);

            Ok(Embedding {
                id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
                node_id: Uuid::parse_str(&row.get::<_, String>(1)?).unwrap(),
                vector,
                dimension: row.get::<_, i64>(3)? as usize,
                created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                    .unwrap()
                    .into(),
            })
        });

        match result {
            Ok(embedding) => Ok(Some(embedding)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    // Helper: Deserialize vector from bytes
    fn deserialize_vector(bytes: &[u8]) -> Vec<f32> {
        bytes
            .chunks_exact(4)
            .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
            .collect()
    }

    // Helper: Normalize vector
    fn normalize(v: &Array1<f32>) -> Array1<f32> {
        let norm = v.dot(v).sqrt();
        if norm > 0.0 {
            v / norm
        } else {
            v.clone()
        }
    }

    // Helper: Calculate cosine similarity
    fn cosine_similarity(a: &Array1<f32>, b: &Array1<f32>) -> f32 {
        a.dot(b)
    }
}

/// Result from similarity search
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarityResult {
    pub id: VectorId,
    pub node_id: Uuid,
    pub similarity: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_store_and_search() {
        let temp_dir = tempfile::tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        let mut store = VectorStore::new(&db_path, 3).unwrap();

        let node1 = Uuid::new_v4();
        let node2 = Uuid::new_v4();

        // Store embeddings
        store.store(node1, vec![1.0, 0.0, 0.0]).unwrap();
        store.store(node2, vec![0.0, 1.0, 0.0]).unwrap();

        // Search
        let query = vec![0.9, 0.1, 0.0];
        let results = store.search(&query, 2).unwrap();

        assert_eq!(results.len(), 2);
        assert_eq!(results[0].node_id, node1); // Should be most similar
        assert!(results[0].similarity > results[1].similarity);
    }

    #[test]
    fn test_dimension_validation() {
        let temp_dir = tempfile::tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        let mut store = VectorStore::new(&db_path, 3).unwrap();

        let node = Uuid::new_v4();
        let result = store.store(node, vec![1.0, 0.0]); // Wrong dimension

        assert!(result.is_err());
    }
}
