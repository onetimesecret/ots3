//! Initialize command

use anyhow::Result;
use colored::Colorize;
use std::path::Path;

pub async fn execute(data_dir: &Path, encrypt: bool) -> Result<()> {
    println!("{}", "Initializing Cognito knowledge graph...".bold());

    // Create data directory
    std::fs::create_dir_all(data_dir)?;

    println!(
        "  {} Data directory: {}",
        "✓".green(),
        data_dir.display().to_string().cyan()
    );

    if encrypt {
        println!("  {} Encryption: {}", "✓".green(), "enabled".green());
    } else {
        println!("  {} Encryption: {}", "✓".green(), "disabled".yellow());
    }

    // Create initial config
    let config = cognito_core::CognitoConfig {
        data_dir: data_dir.to_path_buf(),
        enable_encryption: encrypt,
        vector_dimension: 384,
        privacy: cognito_core::PrivacyConfig::default(),
    };

    // Initialize engine (creates databases)
    let _engine = cognito_core::CognitoEngine::new(config)?;

    println!("\n{}", "✓ Knowledge graph initialized!".green().bold());
    println!("\nNext steps:");
    println!("  • Create your first note: {}", "cognito new".cyan());
    println!("  • Import existing notes: {}", "cognito import <path>".cyan());
    println!("  • View statistics: {}", "cognito stats".cyan());

    Ok(())
}
