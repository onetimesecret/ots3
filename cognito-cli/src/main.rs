//! Cognito CLI - Privacy-First Personal Knowledge Graph
//!
//! Command-line interface for managing your personal knowledge graph.

mod commands;

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "cognito")]
#[command(about = "Privacy-first personal knowledge graph", long_about = None)]
#[command(version)]
struct Cli {
    /// Path to data directory
    #[arg(short, long, default_value = "./cognito-data")]
    data_dir: PathBuf,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new knowledge graph
    Init {
        /// Enable encryption
        #[arg(long, default_value = "true")]
        encrypt: bool,
    },

    /// Create a new note
    New {
        /// Note title
        #[arg(short, long)]
        title: Option<String>,

        /// Import from file
        #[arg(short, long)]
        file: Option<PathBuf>,
    },

    /// Search notes
    Search {
        /// Search query
        query: String,

        /// Search mode: text, semantic, or hybrid
        #[arg(short, long, default_value = "hybrid")]
        mode: String,

        /// Number of results
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },

    /// List all notes
    List {
        /// Number of notes to show
        #[arg(short, long)]
        limit: Option<usize>,
    },

    /// Show note details
    Show {
        /// Note ID or search term
        id: String,
    },

    /// Explore the knowledge graph
    Graph {
        /// Export format (dot, json)
        #[arg(short, long)]
        export: Option<String>,

        /// Node ID to start from
        #[arg(short, long)]
        node: Option<String>,
    },

    /// Import notes from files
    Import {
        /// Directory or file to import
        path: PathBuf,

        /// File pattern (e.g., "*.md")
        #[arg(short, long, default_value = "*.md")]
        pattern: String,
    },

    /// Show statistics
    Stats,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize logging
    if cli.verbose {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .init();
    }

    // Create config
    let config = cognito_core::CognitoConfig {
        data_dir: cli.data_dir.clone(),
        enable_encryption: true,
        vector_dimension: 384,
        privacy: cognito_core::PrivacyConfig::default(),
    };

    match cli.command {
        Commands::Init { encrypt } => {
            commands::init::execute(&cli.data_dir, encrypt).await?;
        }
        Commands::New { title, file } => {
            commands::new::execute(&config, title, file).await?;
        }
        Commands::Search { query, mode, limit } => {
            commands::search::execute(&config, &query, &mode, limit).await?;
        }
        Commands::List { limit } => {
            commands::list::execute(&config, limit).await?;
        }
        Commands::Show { id } => {
            commands::show::execute(&config, &id).await?;
        }
        Commands::Graph { export, node } => {
            commands::graph::execute(&config, export, node).await?;
        }
        Commands::Import { path, pattern } => {
            commands::import::execute(&config, path, &pattern).await?;
        }
        Commands::Stats => {
            commands::stats::execute(&config).await?;
        }
    }

    Ok(())
}

/// Print a success message
#[allow(dead_code)]
fn success(msg: &str) {
    println!("{} {}", "✓".green().bold(), msg);
}

/// Print an error message
#[allow(dead_code)]
fn error(msg: &str) {
    eprintln!("{} {}", "✗".red().bold(), msg);
}

/// Print an info message
#[allow(dead_code)]
fn info(msg: &str) {
    println!("{} {}", "ℹ".blue().bold(), msg);
}
