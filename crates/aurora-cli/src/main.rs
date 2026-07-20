mod commands;
mod installer;

use clap::{Parser, Subcommand};
use colored::*;

#[derive(Parser)]
#[command(name = "aurora")]
#[command(about = "Aurora TDE - Terminal Desktop Environment CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Install a plugin
    Install {
        /// Plugin ID or URL
        #[arg(value_name = "PLUGIN")]
        plugin: String,

        /// Version to install
        #[arg(short, long)]
        version: Option<String>,
    },

    /// Remove an installed plugin
    Remove {
        /// Plugin ID
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },

    /// Search marketplace
    Search {
        /// Search query
        #[arg(value_name = "QUERY")]
        query: String,

        /// Sort by (downloads, rating, latest, alphabetical)
        #[arg(short, long, default_value = "relevance")]
        sort: String,

        /// Limit results
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },

    /// List installed plugins
    List {
        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,
    },

    /// Publish a plugin
    Publish {
        /// Path to plugin manifest
        #[arg(value_name = "MANIFEST")]
        manifest: String,

        /// API token
        #[arg(short, long)]
        token: String,

        /// Dry run (don't actually publish)
        #[arg(long)]
        dry_run: bool,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Install { plugin, version } => {
            println!(
                "{}",
                format!("Installing plugin: {}", plugin).bold().green()
            );
            commands::install::handle(&plugin, version).await?
        }
        Commands::Remove { plugin } => {
            println!(
                "{}",
                format!("Removing plugin: {}", plugin).bold().yellow()
            );
            commands::remove::handle(&plugin).await?
        }
        Commands::Search { query, sort, limit } => {
            println!(
                "{}",
                format!("Searching marketplace for: {}", query).bold().cyan()
            );
            commands::search::handle(&query, &sort, limit).await?
        }
        Commands::List { detailed } => {
            println!(
                "{}",
                "Installed Plugins:".bold().blue()
            );
            commands::list::handle(detailed).await?
        }
        Commands::Publish {
            manifest,
            token,
            dry_run,
        } => {
            println!(
                "{}",
                format!("Publishing plugin from: {}", manifest).bold().green()
            );
            commands::publish::handle(&manifest, &token, dry_run).await?
        }
    }

    Ok(())
}
