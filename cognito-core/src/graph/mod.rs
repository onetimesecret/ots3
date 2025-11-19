//! Graph database module for relationship mapping
//!
//! This module provides a graph database implementation using SQLite
//! for efficient relationship storage and traversal.

use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

pub type NodeId = Uuid;
pub type EdgeId = Uuid;

/// A node in the knowledge graph
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub node_type: NodeType,
    pub label: String,
    pub properties: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Type of node in the graph
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeType {
    Note,
    Concept,
    Person,
    Place,
    Date,
    Project,
    Tag,
    Custom(String),
}

/// An edge connecting two nodes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub id: EdgeId,
    pub source: NodeId,
    pub target: NodeId,
    pub edge_type: EdgeType,
    pub weight: f32,
    pub properties: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Type of edge/relationship
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeType {
    References,
    Contains,
    RelatedTo,
    TemporallyNear,
    Contradicts,
    Supports,
    DerivedFrom,
    Custom(String),
}

/// Graph database for managing nodes and edges
pub struct Graph {
    conn: rusqlite::Connection,
}

impl Graph {
    /// Create a new graph database
    pub fn new(path: &Path) -> Result<Self> {
        let conn = rusqlite::Connection::open(path)?;

        // Initialize schema
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS nodes (
                id TEXT PRIMARY KEY,
                node_type TEXT NOT NULL,
                label TEXT NOT NULL,
                properties TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS edges (
                id TEXT PRIMARY KEY,
                source TEXT NOT NULL,
                target TEXT NOT NULL,
                edge_type TEXT NOT NULL,
                weight REAL NOT NULL DEFAULT 1.0,
                properties TEXT NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (source) REFERENCES nodes(id),
                FOREIGN KEY (target) REFERENCES nodes(id)
            );

            CREATE INDEX IF NOT EXISTS idx_nodes_type ON nodes(node_type);
            CREATE INDEX IF NOT EXISTS idx_nodes_label ON nodes(label);
            CREATE INDEX IF NOT EXISTS idx_edges_source ON edges(source);
            CREATE INDEX IF NOT EXISTS idx_edges_target ON edges(target);
            CREATE INDEX IF NOT EXISTS idx_edges_type ON edges(edge_type);
            "#,
        )?;

        Ok(Self { conn })
    }

    /// Create a new node
    pub fn create_node(&self, node_type: NodeType, label: String) -> Result<Node> {
        let node = Node {
            id: Uuid::new_v4(),
            node_type,
            label,
            properties: serde_json::json!({}),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        self.conn.execute(
            "INSERT INTO nodes (id, node_type, label, properties, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                node.id.to_string(),
                serde_json::to_string(&node.node_type)?,
                node.label,
                serde_json::to_string(&node.properties)?,
                node.created_at.to_rfc3339(),
                node.updated_at.to_rfc3339(),
            ],
        )?;

        Ok(node)
    }

    /// Get a node by ID
    pub fn get_node(&self, id: NodeId) -> Result<Option<Node>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, node_type, label, properties, created_at, updated_at FROM nodes WHERE id = ?1")?;

        let result = stmt.query_row([id.to_string()], |row| {
            Ok(Node {
                id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
                node_type: serde_json::from_str(&row.get::<_, String>(1)?).unwrap(),
                label: row.get(2)?,
                properties: serde_json::from_str(&row.get::<_, String>(3)?).unwrap(),
                created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                    .unwrap()
                    .into(),
                updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                    .unwrap()
                    .into(),
            })
        });

        match result {
            Ok(node) => Ok(Some(node)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Create an edge between two nodes
    pub fn create_edge(
        &self,
        source: NodeId,
        target: NodeId,
        edge_type: EdgeType,
        weight: f32,
    ) -> Result<Edge> {
        let edge = Edge {
            id: Uuid::new_v4(),
            source,
            target,
            edge_type,
            weight,
            properties: serde_json::json!({}),
            created_at: chrono::Utc::now(),
        };

        self.conn.execute(
            "INSERT INTO edges (id, source, target, edge_type, weight, properties, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                edge.id.to_string(),
                edge.source.to_string(),
                edge.target.to_string(),
                serde_json::to_string(&edge.edge_type)?,
                edge.weight,
                serde_json::to_string(&edge.properties)?,
                edge.created_at.to_rfc3339(),
            ],
        )?;

        Ok(edge)
    }

    /// Get all outgoing edges from a node
    pub fn get_outgoing_edges(&self, node_id: NodeId) -> Result<Vec<Edge>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source, target, edge_type, weight, properties, created_at
             FROM edges WHERE source = ?1",
        )?;

        let edges = stmt
            .query_map([node_id.to_string()], |row| {
                Ok(Edge {
                    id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
                    source: Uuid::parse_str(&row.get::<_, String>(1)?).unwrap(),
                    target: Uuid::parse_str(&row.get::<_, String>(2)?).unwrap(),
                    edge_type: serde_json::from_str(&row.get::<_, String>(3)?).unwrap(),
                    weight: row.get(4)?,
                    properties: serde_json::from_str(&row.get::<_, String>(5)?).unwrap(),
                    created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?)
                        .unwrap()
                        .into(),
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(edges)
    }

    /// Find nodes by label pattern
    pub fn find_nodes_by_label(&self, pattern: &str) -> Result<Vec<Node>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, node_type, label, properties, created_at, updated_at
             FROM nodes WHERE label LIKE ?1",
        )?;

        let nodes = stmt
            .query_map([format!("%{}%", pattern)], |row| {
                Ok(Node {
                    id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
                    node_type: serde_json::from_str(&row.get::<_, String>(1)?).unwrap(),
                    label: row.get(2)?,
                    properties: serde_json::from_str(&row.get::<_, String>(3)?).unwrap(),
                    created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                        .unwrap()
                        .into(),
                    updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                        .unwrap()
                        .into(),
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(nodes)
    }

    /// Get statistics about the graph
    pub fn stats(&self) -> Result<GraphStats> {
        let node_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM nodes", [], |row| row.get(0))?;

        let edge_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM edges", [], |row| row.get(0))?;

        Ok(GraphStats {
            node_count: node_count as usize,
            edge_count: edge_count as usize,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphStats {
    pub node_count: usize,
    pub edge_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_node() {
        let temp_dir = tempfile::tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        let mut graph = Graph::new(&db_path).unwrap();

        let node = graph
            .create_node(NodeType::Note, "Test Note".to_string())
            .unwrap();

        assert_eq!(node.label, "Test Note");

        let retrieved = graph.get_node(node.id).unwrap().unwrap();
        assert_eq!(retrieved.id, node.id);
    }

    #[test]
    fn test_create_edge() {
        let temp_dir = tempfile::tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        let mut graph = Graph::new(&db_path).unwrap();

        let node1 = graph
            .create_node(NodeType::Note, "Note 1".to_string())
            .unwrap();
        let node2 = graph
            .create_node(NodeType::Note, "Note 2".to_string())
            .unwrap();

        let edge = graph
            .create_edge(node1.id, node2.id, EdgeType::References, 1.0)
            .unwrap();

        assert_eq!(edge.source, node1.id);
        assert_eq!(edge.target, node2.id);

        let outgoing = graph.get_outgoing_edges(node1.id).unwrap();
        assert_eq!(outgoing.len(), 1);
    }
}
