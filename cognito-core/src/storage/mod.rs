//! Storage module for content management
//!
//! This module provides content storage with full-text search using SQLite FTS5.

use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

pub type ContentId = Uuid;

/// A note or content item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: ContentId,
    pub title: String,
    pub content: String,
    pub tags: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Content store with full-text search
pub struct ContentStore {
    conn: rusqlite::Connection,
}

impl ContentStore {
    /// Create a new content store
    pub fn new(path: &Path) -> Result<Self> {
        let conn = rusqlite::Connection::open(path)?;

        // Initialize schema with FTS5 for full-text search
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS notes (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                content TEXT NOT NULL,
                tags TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            -- Full-text search virtual table
            CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(
                title,
                content,
                content=notes,
                content_rowid=rowid
            );

            -- Triggers to keep FTS index in sync
            CREATE TRIGGER IF NOT EXISTS notes_ai AFTER INSERT ON notes BEGIN
                INSERT INTO notes_fts(rowid, title, content)
                VALUES (new.rowid, new.title, new.content);
            END;

            CREATE TRIGGER IF NOT EXISTS notes_ad AFTER DELETE ON notes BEGIN
                DELETE FROM notes_fts WHERE rowid = old.rowid;
            END;

            CREATE TRIGGER IF NOT EXISTS notes_au AFTER UPDATE ON notes BEGIN
                UPDATE notes_fts SET title = new.title, content = new.content
                WHERE rowid = new.rowid;
            END;

            CREATE INDEX IF NOT EXISTS idx_notes_created ON notes(created_at);
            CREATE INDEX IF NOT EXISTS idx_notes_updated ON notes(updated_at);
            "#,
        )?;

        Ok(Self { conn })
    }

    /// Create a new note
    pub fn create_note(&mut self, title: String, content: String, tags: Vec<String>) -> Result<Note> {
        let note = Note {
            id: Uuid::new_v4(),
            title,
            content,
            tags,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        self.conn.execute(
            "INSERT INTO notes (id, title, content, tags, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                note.id.to_string(),
                note.title,
                note.content,
                serde_json::to_string(&note.tags)?,
                note.created_at.to_rfc3339(),
                note.updated_at.to_rfc3339(),
            ],
        )?;

        Ok(note)
    }

    /// Get a note by ID
    pub fn get_note(&self, id: ContentId) -> Result<Option<Note>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title, content, tags, created_at, updated_at FROM notes WHERE id = ?1")?;

        let result = stmt.query_row([id.to_string()], |row| {
            Ok(Note {
                id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
                title: row.get(1)?,
                content: row.get(2)?,
                tags: serde_json::from_str(&row.get::<_, String>(3)?).unwrap(),
                created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                    .unwrap()
                    .into(),
                updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                    .unwrap()
                    .into(),
            })
        });

        match result {
            Ok(note) => Ok(Some(note)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Update a note
    pub fn update_note(&mut self, id: ContentId, title: String, content: String) -> Result<()> {
        let updated_at = chrono::Utc::now();

        self.conn.execute(
            "UPDATE notes SET title = ?1, content = ?2, updated_at = ?3 WHERE id = ?4",
            rusqlite::params![title, content, updated_at.to_rfc3339(), id.to_string()],
        )?;

        Ok(())
    }

    /// Delete a note
    pub fn delete_note(&mut self, id: ContentId) -> Result<()> {
        self.conn.execute(
            "DELETE FROM notes WHERE id = ?1",
            rusqlite::params![id.to_string()],
        )?;

        Ok(())
    }

    /// Full-text search across notes
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<Note>> {
        let mut stmt = self.conn.prepare(
            "SELECT n.id, n.title, n.content, n.tags, n.created_at, n.updated_at
             FROM notes n
             INNER JOIN notes_fts fts ON n.rowid = fts.rowid
             WHERE notes_fts MATCH ?1
             ORDER BY rank
             LIMIT ?2",
        )?;

        let notes = stmt
            .query_map(rusqlite::params![query, limit as i64], |row| {
                Ok(Note {
                    id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
                    title: row.get(1)?,
                    content: row.get(2)?,
                    tags: serde_json::from_str(&row.get::<_, String>(3)?).unwrap(),
                    created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                        .unwrap()
                        .into(),
                    updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                        .unwrap()
                        .into(),
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(notes)
    }

    /// Get all notes
    pub fn get_all_notes(&self, limit: Option<usize>) -> Result<Vec<Note>> {
        let query = match limit {
            Some(l) => format!("SELECT id, title, content, tags, created_at, updated_at FROM notes ORDER BY updated_at DESC LIMIT {}", l),
            None => "SELECT id, title, content, tags, created_at, updated_at FROM notes ORDER BY updated_at DESC".to_string(),
        };

        let mut stmt = self.conn.prepare(&query)?;

        let notes = stmt
            .query_map([], |row| {
                Ok(Note {
                    id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
                    title: row.get(1)?,
                    content: row.get(2)?,
                    tags: serde_json::from_str(&row.get::<_, String>(3)?).unwrap(),
                    created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                        .unwrap()
                        .into(),
                    updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                        .unwrap()
                        .into(),
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(notes)
    }

    /// Get statistics
    pub fn stats(&self) -> Result<StorageStats> {
        let note_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))?;

        Ok(StorageStats {
            note_count: note_count as usize,
        })
    }
}

/// Storage statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageStats {
    pub note_count: usize,
}

/// Trait for storage backends
pub trait Storage {
    /// Initialize the storage backend
    fn init(&mut self) -> Result<()>;

    /// Get statistics
    fn get_stats(&self) -> Result<StorageStats>;
}

impl Storage for ContentStore {
    fn init(&mut self) -> Result<()> {
        // Already initialized in new()
        Ok(())
    }

    fn get_stats(&self) -> Result<StorageStats> {
        self.stats()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_and_get_note() {
        let temp_dir = tempfile::tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        let mut store = ContentStore::new(&db_path).unwrap();

        let note = store
            .create_note(
                "Test Note".to_string(),
                "This is test content".to_string(),
                vec!["test".to_string()],
            )
            .unwrap();

        let retrieved = store.get_note(note.id).unwrap().unwrap();
        assert_eq!(retrieved.title, "Test Note");
        assert_eq!(retrieved.content, "This is test content");
    }

    #[test]
    fn test_full_text_search() {
        let temp_dir = tempfile::tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        let mut store = ContentStore::new(&db_path).unwrap();

        store
            .create_note(
                "Rust Programming".to_string(),
                "Rust is a systems programming language".to_string(),
                vec![],
            )
            .unwrap();

        store
            .create_note(
                "Python Guide".to_string(),
                "Python is a high-level language".to_string(),
                vec![],
            )
            .unwrap();

        let results = store.search("Rust", 10).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Rust Programming");
    }

    #[test]
    fn test_update_note() {
        let temp_dir = tempfile::tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        let mut store = ContentStore::new(&db_path).unwrap();

        let note = store
            .create_note("Original".to_string(), "Original content".to_string(), vec![])
            .unwrap();

        store
            .update_note(note.id, "Updated".to_string(), "Updated content".to_string())
            .unwrap();

        let updated = store.get_note(note.id).unwrap().unwrap();
        assert_eq!(updated.title, "Updated");
        assert_eq!(updated.content, "Updated content");
    }
}
