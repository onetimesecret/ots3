//! New note command

use anyhow::Result;
use cognito_core::CognitoConfig;
use colored::Colorize;
use dialoguer::{theme::ColorfulTheme, Input, Editor};
use std::path::PathBuf;

pub async fn execute(
    config: &CognitoConfig,
    title: Option<String>,
    file: Option<PathBuf>,
) -> Result<()> {
    let engine = cognito_core::CognitoEngine::new(config.clone())?;

    let (note_title, content) = if let Some(file_path) = file {
        // Import from file
        let content = std::fs::read_to_string(&file_path)?;
        let title = title.unwrap_or_else(|| {
            file_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Untitled")
                .to_string()
        });
        (title, content)
    } else {
        // Interactive creation
        let title = if let Some(t) = title {
            t
        } else {
            Input::<String>::with_theme(&ColorfulTheme::default())
                .with_prompt("Title")
                .interact_text()?
        };

        let content = Editor::new()
            .edit("# Write your note here...\n")?
            .unwrap_or_default();

        (title, content)
    };

    if content.trim().is_empty() {
        println!("{}", "Note creation cancelled (empty content)".yellow());
        return Ok(());
    }

    // Create note in storage
    let note = engine
        .content_store()
        .create_note(note_title.clone(), content.clone(), vec![])?;

    // Create graph node
    let node = engine
        .graph()
        .create_node(cognito_core::graph::NodeType::Note, note_title.clone())?;

    // Generate and store embedding
    println!("{}", "Generating semantic embeddings...".dimmed());
    let llm_config = cognito_llm::ModelConfig::default();
    let llm_engine = cognito_llm::LLMEngine::new(llm_config).await?;

    let embedding = llm_engine.embed(&content).await?;
    engine.vector_store().store(node.id, embedding)?;

    // Extract entities
    println!("{}", "Extracting entities...".dimmed());
    let extractor = cognito_core::entity::EntityExtractor::new()?;
    let entities = extractor.extract(&content)?;

    // Link entities to graph
    for entity in entities.iter().take(5) {
        // Limit to top entities
        let entity_node = engine.graph().create_node(
            entity.entity_type.clone().into(),
            entity.text.clone(),
        )?;

        engine.graph().create_edge(
            node.id,
            entity_node.id,
            cognito_core::graph::EdgeType::References,
            0.8,
        )?;
    }

    println!("\n{} Note created!", "✓".green().bold());
    println!("  ID: {}", note.id.to_string().cyan());
    println!("  Title: {}", note_title.bold());
    println!("  Entities extracted: {}", entities.len().to_string().cyan());

    Ok(())
}
