//! Import command

use anyhow::Result;
use cognito_core::CognitoConfig;
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::PathBuf;
use walkdir::WalkDir;

pub async fn execute(config: &CognitoConfig, path: PathBuf, pattern: &str) -> Result<()> {
    let engine = cognito_core::CognitoEngine::new(config.clone())?;

    println!(
        "{} Scanning: {}",
        "→".blue().bold(),
        path.display().to_string().cyan()
    );

    // Collect files to import
    let mut files = Vec::new();

    if path.is_file() {
        files.push(path);
    } else {
        // Use ignore crate to respect .gitignore
        let walker = ignore::WalkBuilder::new(&path)
            .standard_filters(true)
            .build();

        for entry in walker {
            let entry = entry?;
            let file_path = entry.path();

            if file_path.is_file() {
                if let Some(ext) = file_path.extension() {
                    if pattern.contains(&format!("*.{}", ext.to_string_lossy())) {
                        files.push(file_path.to_path_buf());
                    }
                }
            }
        }
    }

    if files.is_empty() {
        println!("{}", "No files found to import".yellow());
        return Ok(());
    }

    println!("Found {} files to import\n", files.len().to_string().green());

    // Initialize LLM engine for embeddings
    let llm_config = cognito_llm::ModelConfig::default();
    let llm_engine = cognito_llm::LLMEngine::new(llm_config).await?;

    let extractor = cognito_core::entity::EntityExtractor::new()?;

    // Progress bar
    let pb = ProgressBar::new(files.len() as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}")?
            .progress_chars("=>-"),
    );

    let mut imported = 0;
    let mut errors = 0;

    for file in files {
        let file_name = file
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        pb.set_message(file_name.to_string());

        match import_file(&engine, &llm_engine, &extractor, &file).await {
            Ok(_) => {
                imported += 1;
            }
            Err(e) => {
                errors += 1;
                eprintln!("{} Failed to import {}: {}", "✗".red(), file_name, e);
            }
        }

        pb.inc(1);
    }

    pb.finish_with_message("Done!");

    println!();
    println!(
        "{} Successfully imported {} files",
        "✓".green().bold(),
        imported.to_string().green()
    );

    if errors > 0 {
        println!(
            "{} Failed to import {} files",
            "!".yellow().bold(),
            errors.to_string().yellow()
        );
    }

    Ok(())
}

async fn import_file(
    engine: &cognito_core::CognitoEngine,
    llm_engine: &cognito_llm::LLMEngine,
    extractor: &cognito_core::entity::EntityExtractor,
    file: &PathBuf,
) -> Result<()> {
    let content = std::fs::read_to_string(file)?;

    let title = file
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled")
        .to_string();

    // Create note
    let note = engine
        .content_store()
        .create_note(title.clone(), content.clone(), vec![])?;

    // Create graph node
    let node = engine
        .graph()
        .create_node(cognito_core::graph::NodeType::Note, title)?;

    // Generate embedding
    let embedding = llm_engine.embed(&content).await?;
    engine.vector_store().store(node.id, embedding)?;

    // Extract and link entities
    let entities = extractor.extract(&content)?;
    for entity in entities.iter().take(5) {
        let entity_node = engine
            .graph()
            .create_node(entity.entity_type.clone().into(), entity.text.clone())?;

        engine.graph().create_edge(
            node.id,
            entity_node.id,
            cognito_core::graph::EdgeType::References,
            0.7,
        )?;
    }

    Ok(())
}
