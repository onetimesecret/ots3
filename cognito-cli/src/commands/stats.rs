//! Statistics command

use anyhow::Result;
use cognito_core::CognitoConfig;
use colored::Colorize;

pub async fn execute(config: &CognitoConfig) -> Result<()> {
    let engine = cognito_core::CognitoEngine::new(config.clone())?;

    println!("{}", "Cognito Knowledge Graph Statistics".bold().cyan());
    println!("{}", "═".repeat(50).dimmed());

    // Storage stats
    let storage_stats = engine.content_store().stats()?;
    println!("\n{}", "Storage".bold());
    println!("  Notes: {}", storage_stats.note_count.to_string().green());

    // Graph stats
    let graph_stats = engine.graph().stats()?;
    println!("\n{}", "Graph".bold());
    println!("  Nodes: {}", graph_stats.node_count.to_string().green());
    println!("  Edges: {}", graph_stats.edge_count.to_string().green());

    if graph_stats.node_count > 0 && graph_stats.edge_count > 0 {
        let avg_connections =
            graph_stats.edge_count as f64 / graph_stats.node_count as f64;
        println!(
            "  Avg connections per node: {:.2}",
            avg_connections.to_string().cyan()
        );
    }

    // Privacy settings
    println!("\n{}", "Privacy".bold());
    println!(
        "  Encryption: {}",
        if config.enable_encryption {
            "enabled".green()
        } else {
            "disabled".yellow()
        }
    );
    println!(
        "  Telemetry: {}",
        if config.privacy.telemetry {
            "enabled".yellow()
        } else {
            "disabled".green()
        }
    );

    // Data location
    println!("\n{}", "Storage".bold());
    println!(
        "  Data directory: {}",
        config.data_dir.display().to_string().cyan()
    );

    // Calculate approximate size
    if let Ok(metadata) = std::fs::metadata(&config.data_dir) {
        if metadata.is_dir() {
            if let Ok(size) = get_dir_size(&config.data_dir) {
                println!("  Size: {}", format_bytes(size).cyan());
            }
        }
    }

    println!();

    Ok(())
}

fn get_dir_size(path: &std::path::Path) -> Result<u64> {
    let mut total = 0;

    for entry in walkdir::WalkDir::new(path) {
        let entry = entry?;
        if entry.file_type().is_file() {
            total += entry.metadata()?.len();
        }
    }

    Ok(total)
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} bytes", bytes)
    }
}
