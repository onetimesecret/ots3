//! Show command

use anyhow::Result;
use cognito_core::CognitoConfig;
use colored::Colorize;
use uuid::Uuid;

pub async fn execute(config: &CognitoConfig, id: &str) -> Result<()> {
    let engine = cognito_core::CognitoEngine::new(config.clone())?;

    // Try to parse as UUID
    let note = if let Ok(uuid) = Uuid::parse_str(id) {
        engine.content_store().get_note(uuid)?
    } else {
        // Search by title
        let results = engine.content_store().search(id, 1)?;
        results.into_iter().next()
    };

    if let Some(note) = note {
        println!("{}", "─".repeat(80).dimmed());
        println!("{}", note.title.bold().cyan());
        println!("{}", "─".repeat(80).dimmed());
        println!();
        println!("{}", note.content);
        println!();
        println!("{}", "─".repeat(80).dimmed());
        println!("ID: {}", note.id.to_string().dimmed());
        println!(
            "Created: {}",
            note.created_at.format("%Y-%m-%d %H:%M:%S").to_string()
        );
        println!(
            "Updated: {}",
            note.updated_at.format("%Y-%m-%d %H:%M:%S").to_string()
        );

        if !note.tags.is_empty() {
            println!("Tags: {}", note.tags.join(", ").cyan());
        }
    } else {
        println!("{} Note not found: {}", "✗".red(), id);
    }

    Ok(())
}
