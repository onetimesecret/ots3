use anyhow::Result;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::AppHandle;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub title: String,
    pub body: String,
    pub hash: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Edge {
    pub src: String,
    pub dst: String,
    pub label: String,
    pub weight: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeEmbedding {
    pub node_id: String,
    pub embedding: Vec<f32>,
}

pub fn get_db_path(app_handle: &AppHandle) -> Result<PathBuf> {
    let app_dir = app_handle
        .path_resolver()
        .app_data_dir()
        .ok_or_else(|| anyhow::anyhow!("Failed to get app data directory"))?;

    std::fs::create_dir_all(&app_dir)?;
    Ok(app_dir.join("knowledge_graph.db"))
}

pub fn init_database(app_handle: &AppHandle) -> Result<()> {
    let db_path = get_db_path(app_handle)?;
    let conn = Connection::open(&db_path)?;

    // Create nodes table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS nodes (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            body TEXT NOT NULL,
            hash TEXT NOT NULL UNIQUE,
            created_at TEXT NOT NULL
        )",
        [],
    )?;

    // Create edges table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS edges (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            src TEXT NOT NULL,
            dst TEXT NOT NULL,
            label TEXT NOT NULL,
            weight REAL NOT NULL,
            FOREIGN KEY(src) REFERENCES nodes(id),
            FOREIGN KEY(dst) REFERENCES nodes(id),
            UNIQUE(src, dst, label)
        )",
        [],
    )?;

    // Create embeddings table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS embeddings (
            node_id TEXT PRIMARY KEY,
            embedding BLOB NOT NULL,
            FOREIGN KEY(node_id) REFERENCES nodes(id)
        )",
        [],
    )?;

    // Create indices
    conn.execute("CREATE INDEX IF NOT EXISTS idx_nodes_hash ON nodes(hash)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_edges_src ON edges(src)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_edges_dst ON edges(dst)", [])?;

    Ok(())
}

pub fn get_connection(app_handle: &AppHandle) -> Result<Connection> {
    let db_path = get_db_path(app_handle)?;
    Ok(Connection::open(db_path)?)
}

pub fn insert_node(conn: &Connection, node: &Node) -> Result<()> {
    conn.execute(
        "INSERT INTO nodes (id, title, body, hash, created_at) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(hash) DO NOTHING",
        params![
            &node.id,
            &node.title,
            &node.body,
            &node.hash,
            &node.created_at.to_rfc3339(),
        ],
    )?;
    Ok(())
}

pub fn insert_edge(conn: &Connection, edge: &Edge) -> Result<()> {
    conn.execute(
        "INSERT INTO edges (src, dst, label, weight) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(src, dst, label) DO UPDATE SET weight = ?4",
        params![&edge.src, &edge.dst, &edge.label, edge.weight],
    )?;
    Ok(())
}

pub fn get_all_nodes(conn: &Connection) -> Result<Vec<Node>> {
    let mut stmt = conn.prepare("SELECT id, title, body, hash, created_at FROM nodes")?;
    let nodes = stmt
        .query_map([], |row| {
            let created_at_str: String = row.get(4)?;
            let created_at = created_at_str
                .parse()
                .map_err(|e| rusqlite::Error::FromSqlConversionFailure(
                    4,
                    rusqlite::types::Type::Text,
                    Box::new(e),
                ))?;

            Ok(Node {
                id: row.get(0)?,
                title: row.get(1)?,
                body: row.get(2)?,
                hash: row.get(3)?,
                created_at,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(nodes)
}

pub fn get_all_edges(conn: &Connection) -> Result<Vec<Edge>> {
    let mut stmt = conn.prepare("SELECT src, dst, label, weight FROM edges")?;
    let edges = stmt
        .query_map([], |row| {
            Ok(Edge {
                src: row.get(0)?,
                dst: row.get(1)?,
                label: row.get(2)?,
                weight: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(edges)
}

pub fn insert_embedding(conn: &Connection, node_id: &str, embedding: &[f32]) -> Result<()> {
    let bytes: Vec<u8> = embedding
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect();

    conn.execute(
        "INSERT INTO embeddings (node_id, embedding) VALUES (?1, ?2)
         ON CONFLICT(node_id) DO UPDATE SET embedding = ?2",
        params![node_id, &bytes],
    )?;
    Ok(())
}

pub fn get_embedding(conn: &Connection, node_id: &str) -> Result<Vec<f32>> {
    let bytes: Vec<u8> = conn.query_row(
        "SELECT embedding FROM embeddings WHERE node_id = ?1",
        params![node_id],
        |row| row.get(0),
    )?;

    let embedding: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect();

    Ok(embedding)
}

pub fn calculate_hash(content: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    format!("{:x}", hasher.finalize())
}
