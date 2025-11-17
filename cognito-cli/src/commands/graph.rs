//! Graph exploration command

use anyhow::Result;
use cognito_core::CognitoConfig;
use colored::Colorize;
use uuid::Uuid;

pub async fn execute(
    config: &CognitoConfig,
    export: Option<String>,
    node: Option<String>,
) -> Result<()> {
    let engine = cognito_core::CognitoEngine::new(config.clone())?;

    let stats = engine.graph().stats()?;

    println!("{}", "Knowledge Graph Overview".bold().cyan());
    println!("{}", "─".repeat(40).dimmed());
    println!("Nodes: {}", stats.node_count.to_string().green());
    println!("Edges: {}", stats.edge_count.to_string().green());
    println!();

    if let Some(node_id_str) = node {
        // Show specific node and its connections
        if let Ok(node_id) = Uuid::parse_str(&node_id_str) {
            if let Some(node) = engine.graph().get_node(node_id)? {
                println!("{}", "Node Details".bold());
                println!("{}", "─".repeat(40).dimmed());
                println!("Label: {}", node.label.bold());
                println!("Type: {:?}", node.node_type);
                println!();

                let edges = engine.graph().get_outgoing_edges(node_id)?;
                if !edges.is_empty() {
                    println!("{}", "Connected To:".bold());
                    for edge in edges.iter().take(10) {
                        if let Some(target) = engine.graph().get_node(edge.target)? {
                            println!(
                                "  → {} ({:?}, weight: {:.2})",
                                target.label.cyan(),
                                edge.edge_type,
                                edge.weight
                            );
                        }
                    }
                }
            } else {
                println!("{} Node not found", "✗".red());
            }
        }
    }

    if let Some(format) = export {
        match format.as_str() {
            "json" => {
                println!("\n{}", "Export to JSON not yet implemented".yellow());
                println!("Coming in Phase 2!");
            }
            "dot" => {
                println!("\n{}", "Export to DOT not yet implemented".yellow());
                println!("Coming in Phase 2!");
            }
            _ => {
                println!("{} Unknown export format: {}", "✗".red(), format);
            }
        }
    }

    Ok(())
}
