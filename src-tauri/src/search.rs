use anyhow::Result;
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::*;
use tantivy::{Index, IndexWriter, TantivyDocument};
use std::path::PathBuf;
use tauri::AppHandle;

pub struct SearchIndex {
    index: Index,
    writer: IndexWriter,
    schema: Schema,
}

impl SearchIndex {
    pub fn new(index_path: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&index_path)?;

        let mut schema_builder = Schema::builder();
        schema_builder.add_text_field("id", STRING | STORED);
        schema_builder.add_text_field("title", TEXT | STORED);
        schema_builder.add_text_field("body", TEXT | STORED);
        let schema = schema_builder.build();

        let index = Index::create_in_dir(&index_path, schema.clone())?;
        let writer = index.writer(50_000_000)?; // 50MB buffer

        Ok(Self {
            index,
            writer,
            schema,
        })
    }

    pub fn add_document(&mut self, id: &str, title: &str, body: &str) -> Result<()> {
        let id_field = self.schema.get_field("id")
            .ok_or_else(|| anyhow::anyhow!("Schema field 'id' not found"))?;
        let title_field = self.schema.get_field("title")
            .ok_or_else(|| anyhow::anyhow!("Schema field 'title' not found"))?;
        let body_field = self.schema.get_field("body")
            .ok_or_else(|| anyhow::anyhow!("Schema field 'body' not found"))?;

        let mut doc = TantivyDocument::default();
        doc.add_text(id_field, id);
        doc.add_text(title_field, title);
        doc.add_text(body_field, body);

        self.writer.add_document(doc)?;
        self.writer.commit()?;

        Ok(())
    }

    pub fn search(&self, query_str: &str, limit: usize) -> Result<Vec<(String, String, String)>> {
        let reader = self.index.reader()?;
        let searcher = reader.searcher();

        let title_field = self.schema.get_field("title")
            .ok_or_else(|| anyhow::anyhow!("Schema field 'title' not found"))?;
        let body_field = self.schema.get_field("body")
            .ok_or_else(|| anyhow::anyhow!("Schema field 'body' not found"))?;
        let id_field = self.schema.get_field("id")
            .ok_or_else(|| anyhow::anyhow!("Schema field 'id' not found"))?;

        let query_parser = QueryParser::for_index(&self.index, vec![title_field, body_field]);
        let query = query_parser.parse_query(query_str)?;

        let top_docs = searcher.search(&query, &TopDocs::with_limit(limit))?;

        let mut results = Vec::new();
        for (_score, doc_address) in top_docs {
            let retrieved_doc = searcher.doc(doc_address)?;
            let id = retrieved_doc
                .get_first(id_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let title = retrieved_doc
                .get_first(title_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let body = retrieved_doc
                .get_first(body_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            results.push((id, title, body));
        }

        Ok(results)
    }
}

pub fn get_index_path(app_handle: &AppHandle) -> Result<PathBuf> {
    let app_dir = app_handle
        .path_resolver()
        .app_data_dir()
        .ok_or_else(|| anyhow::anyhow!("Failed to get app data directory"))?;
    Ok(app_dir.join("search_index"))
}
