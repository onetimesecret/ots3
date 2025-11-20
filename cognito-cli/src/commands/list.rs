//! List command

use anyhow::Result;
use cognito_core::CognitoConfig;
use colored::Colorize;

pub async fn execute(config: &CognitoConfig, limit: Option<usize>) -> Result<()> {
    let engine = cognito_core::CognitoEngine::new(config.clone())?;

    let notes = engine.content_store().get_all_notes(limit)?;

    if notes.is_empty() {
        println!("{}", "No notes found".yellow());
        println!("\nCreate your first note with: {}", "cognito new".cyan());
        return Ok(());
    }

    println!(
        "{} {} notes:\n",
        "→".blue().bold(),
        notes.len().to_string().green()
    );

    for (i, note) in notes.iter().enumerate() {
        println!("{}. {}", i + 1, note.title.bold());
        println!("   ID: {}", note.id.to_string().dimmed());
        println!(
            "   Updated: {}",
            note.updated_at.format("%Y-%m-%d %H:%M").to_string().dimmed()
        );

        if !note.tags.is_empty() {
            println!("   Tags: {}", note.tags.join(", ").cyan());
        }

        println!();
    }

    Ok(())
}
