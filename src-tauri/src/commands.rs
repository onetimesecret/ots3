use crate::db::{self, Node, Edge, calculate_hash};
use crate::search::{SearchIndex, get_index_path};
use crate::nlp::{NlpPipeline, cosine_similarity};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use uuid::Uuid;
use chrono::Utc;
use std::sync::Mutex;

#[derive(Debug, Serialize, Deserialize)]
pub struct GraphData {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImportRequest {
    pub file_path: String,
    pub file_type: String, // "markdown", "html", "pdf", "text"
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub title: String,
    pub body: String,
    pub score: f32,
}

#[tauri::command]
pub async fn add_node(
    app: AppHandle,
    title: String,
    body: String,
) -> Result<Node, String> {
    let conn = db::get_connection(&app).map_err(|e| e.to_string())?;

    let hash = calculate_hash(&body);
    let node = Node {
        id: Uuid::new_v4().to_string(),
        title,
        body,
        hash,
        created_at: Utc::now(),
    };

    db::insert_node(&conn, &node).map_err(|e| e.to_string())?;

    // Index for full-text search
    let index_path = get_index_path(&app).map_err(|e| e.to_string())?;
    let mut search_index = SearchIndex::new(index_path).map_err(|e| e.to_string())?;
    search_index
        .add_document(&node.id, &node.title, &node.body)
        .map_err(|e| e.to_string())?;

    // Generate embedding (placeholder for now)
    // let nlp = NlpPipeline::new().map_err(|e| e.to_string())?;
    // let embedding = nlp.generate_embedding(&node.body).map_err(|e| e.to_string())?;
    // db::insert_embedding(&conn, &node.id, &embedding).map_err(|e| e.to_string())?;

    Ok(node)
}

#[tauri::command]
pub async fn add_edge(
    app: AppHandle,
    src: String,
    dst: String,
    label: String,
    weight: f64,
) -> Result<Edge, String> {
    let conn = db::get_connection(&app).map_err(|e| e.to_string())?;

    let edge = Edge {
        src,
        dst,
        label,
        weight,
    };

    db::insert_edge(&conn, &edge).map_err(|e| e.to_string())?;
    Ok(edge)
}

#[tauri::command]
pub async fn search_nodes(
    app: AppHandle,
    query: String,
    limit: usize,
) -> Result<Vec<SearchResult>, String> {
    let index_path = get_index_path(&app).map_err(|e| e.to_string())?;
    let search_index = SearchIndex::new(index_path).map_err(|e| e.to_string())?;

    let results = search_index
        .search(&query, limit)
        .map_err(|e| e.to_string())?;

    Ok(results
        .into_iter()
        .map(|(id, title, body)| SearchResult {
            id,
            title,
            body,
            score: 1.0, // Placeholder score
        })
        .collect())
}

#[tauri::command]
pub async fn get_graph(app: AppHandle) -> Result<GraphData, String> {
    let conn = db::get_connection(&app).map_err(|e| e.to_string())?;

    let nodes = db::get_all_nodes(&conn).map_err(|e| e.to_string())?;
    let edges = db::get_all_edges(&conn).map_err(|e| e.to_string())?;

    Ok(GraphData { nodes, edges })
}

#[tauri::command]
pub async fn import_file(
    app: AppHandle,
    request: ImportRequest,
) -> Result<Node, String> {
    // Read file content based on type
    let content = match request.file_type.as_str() {
        "markdown" | "text" => {
            std::fs::read_to_string(&request.file_path).map_err(|e| e.to_string())?
        }
        "pdf" => {
            // Placeholder for PDF extraction
            format!("PDF content from: {}", request.file_path)
        }
        "html" => {
            // Placeholder for HTML extraction
            std::fs::read_to_string(&request.file_path).map_err(|e| e.to_string())?
        }
        _ => return Err("Unsupported file type".to_string()),
    };

    let title = std::path::Path::new(&request.file_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Untitled")
        .to_string();

    add_node(app, title, content).await
}

#[tauri::command]
pub async fn export_graph(
    app: AppHandle,
    format: String,
    output_path: String,
) -> Result<String, String> {
    let graph_data = get_graph(app).await?;

    match format.as_str() {
        "gexf" => export_to_gexf(&graph_data, &output_path)?,
        "dot" => export_to_dot(&graph_data, &output_path)?,
        _ => return Err("Unsupported export format".to_string()),
    }

    Ok(output_path)
}

#[tauri::command]
pub async fn get_node_embeddings(
    app: AppHandle,
    node_id: String,
) -> Result<Vec<f32>, String> {
    let conn = db::get_connection(&app).map_err(|e| e.to_string())?;
    db::get_embedding(&conn, &node_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn similar_nodes(
    app: AppHandle,
    node_id: String,
    limit: usize,
) -> Result<Vec<(String, f32)>, String> {
    let conn = db::get_connection(&app).map_err(|e| e.to_string())?;

    let target_embedding = db::get_embedding(&conn, &node_id).map_err(|e| e.to_string())?;
    let all_nodes = db::get_all_nodes(&conn).map_err(|e| e.to_string())?;

    let mut similarities: Vec<(String, f32)> = Vec::new();

    for node in all_nodes {
        if node.id == node_id {
            continue;
        }

        if let Ok(embedding) = db::get_embedding(&conn, &node.id) {
            let similarity = cosine_similarity(&target_embedding, &embedding);
            similarities.push((node.id, similarity));
        }
    }

    similarities.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    similarities.truncate(limit);

    Ok(similarities)
}

fn export_to_gexf(graph_data: &GraphData, output_path: &str) -> Result<(), String> {
    // Placeholder GEXF export
    let mut gexf = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    gexf.push_str("<gexf xmlns=\"http://www.gexf.net/1.2draft\" version=\"1.2\">\n");
    gexf.push_str("  <graph mode=\"static\" defaultedgetype=\"directed\">\n");
    gexf.push_str("    <nodes>\n");

    for node in &graph_data.nodes {
        gexf.push_str(&format!("      <node id=\"{}\" label=\"{}\" />\n", node.id, node.title));
    }

    gexf.push_str("    </nodes>\n");
    gexf.push_str("    <edges>\n");

    for (i, edge) in graph_data.edges.iter().enumerate() {
        gexf.push_str(&format!(
            "      <edge id=\"{}\" source=\"{}\" target=\"{}\" label=\"{}\" weight=\"{}\" />\n",
            i, edge.src, edge.dst, edge.label, edge.weight
        ));
    }

    gexf.push_str("    </edges>\n");
    gexf.push_str("  </graph>\n");
    gexf.push_str("</gexf>\n");

    std::fs::write(output_path, gexf).map_err(|e| e.to_string())
}

fn export_to_dot(graph_data: &GraphData, output_path: &str) -> Result<(), String> {
    // Placeholder DOT export
    let mut dot = String::from("digraph KnowledgeGraph {\n");

    for node in &graph_data.nodes {
        dot.push_str(&format!("  \"{}\" [label=\"{}\"];\n", node.id, node.title));
    }

    for edge in &graph_data.edges {
        dot.push_str(&format!(
            "  \"{}\" -> \"{}\" [label=\"{}\", weight=\"{}\"];\n",
            edge.src, edge.dst, edge.label, edge.weight
        ));
    }

    dot.push_str("}\n");

    std::fs::write(output_path, dot).map_err(|e| e.to_string())
}
