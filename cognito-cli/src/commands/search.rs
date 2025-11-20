//! Search command

use anyhow::Result;
use cognito_core::CognitoConfig;
use colored::Colorize;

pub async fn execute(config: &CognitoConfig, query: &str, mode: &str, limit: usize) -> Result<()> {
    let engine = cognito_core::CognitoEngine::new(config.clone())?;

    println!(
        "{} Searching for: {} (mode: {})",
        "→".blue().bold(),
        query.cyan().bold(),
        mode.yellow()
    );

    match mode {
        "text" => {
            // Full-text search
            let results = engine.content_store().search(query, limit)?;

            if results.is_empty() {
                println!("\n{}", "No results found".yellow());
                return Ok(());
            }

            println!("\nFound {} results:\n", results.len().to_string().green());

            for (i, note) in results.iter().enumerate() {
                println!("{}. {}", i + 1, note.title.bold());
                println!("   ID: {}", note.id.to_string().dimmed());

                let preview = note.content.chars().take(100).collect::<String>();
                println!("   {}", preview.dimmed());
                println!();
            }
        }
        "semantic" => {
            // Semantic search using embeddings
            let llm_config = cognito_llm::ModelConfig::default();
            let llm_engine = cognito_llm::LLMEngine::new(llm_config).await?;

            let query_embedding = llm_engine.embed(query).await?;
            let results = engine.vector_store().search(&query_embedding, limit)?;

            if results.is_empty() {
                println!("\n{}", "No results found".yellow());
                return Ok(());
            }

            println!("\nFound {} results:\n", results.len().to_string().green());

            for (i, result) in results.iter().enumerate() {
                // Get the node
                if let Some(node) = engine.graph().get_node(result.node_id)? {
                    println!(
                        "{}. {} (similarity: {:.2}%)",
                        i + 1,
                        node.label.bold(),
                        result.similarity * 100.0
                    );
                    println!("   ID: {}", result.node_id.to_string().dimmed());
                    println!();
                }
            }
        }
        "hybrid" => {
            // Hybrid search: combine text and semantic
            println!("{}", "\n=== Text Search Results ===".bold());
            let text_results = engine.content_store().search(query, limit / 2)?;

            for (i, note) in text_results.iter().take(3).enumerate() {
                println!("{}. {}", i + 1, note.title.bold());
                let preview = note.content.chars().take(80).collect::<String>();
                println!("   {}", preview.dimmed());
            }

            println!("{}", "\n=== Semantic Search Results ===".bold());
            let llm_config = cognito_llm::ModelConfig::default();
            let llm_engine = cognito_llm::LLMEngine::new(llm_config).await?;

            let query_embedding = llm_engine.embed(query).await?;
            let semantic_results = engine.vector_store().search(&query_embedding, limit / 2)?;

            for (i, result) in semantic_results.iter().take(3).enumerate() {
                if let Some(node) = engine.graph().get_node(result.node_id)? {
                    println!(
                        "{}. {} ({:.0}%)",
                        i + 1,
                        node.label.bold(),
                        result.similarity * 100.0
                    );
                }
            }
        }
        _ => {
            println!("{} Invalid search mode: {}", "✗".red(), mode);
            println!("Valid modes: text, semantic, hybrid");
        }
    }

    Ok(())
}
