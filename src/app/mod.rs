use std::path::{Path, PathBuf};
use clap::Subcommand;

use crate::error::AppError;
use crate::files::catalog::Catalog;
use crate::scan::scan;

pub mod cli;
pub mod tui;

/// Commands available to the command-line and interactive interfaces
///
/// Here are some examples :
/// ```Bash
/// $ medman scan --path ./music
/// $ medman search 'artist:"Fleetwood Mac"'
/// $ medman write2md 'artist:"Fleetwood Mac"' --output music.md
/// $ medman write2m3u 'artist:"Fleetwood Mac"' --output playlist.m3u
/// $ medman write2json --output catalog.json
/// $ medman save --output catalog.json
/// $ medman tag favorite 'artist:"Fleetwood Mac"'
/// $ medman scrap 'artist:"Fleetwood Mac"'
/// ```
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Scan a directory for media files
    #[command(name = "scan")]
    Scan {
        /// Directory to scan (defaults to the current directory)
        #[arg(long)]
        path: Option<PathBuf>,
    },

    /// Search the saved catalog
    #[command(name = "search")]
    Search {
        /// Search query
        query: String,
    },

    /// Export matching media to a Markdown file
    #[command(name = "write2md")]
    Write2Md {
        /// Search query
        query: String,
        /// Output file path
        #[arg(long)]
        output: PathBuf,
        /// Enable hard export mode
        #[arg(long)]
        hard: bool,
    },

    /// Export matching media to an M3U playlist
    #[command(name = "write2m3u")]
    Write2M3u {
        /// Search query
        query: String,
        /// Output file path
        #[arg(long)]
        output: PathBuf,
        /// Enable hard export mode
        #[arg(long)]
        hard: bool,
    },

    /// Write the catalog to a JSON file
    #[command(name = "write2json")]
    Write2Json {
        /// Output file path
        #[arg(long)]
        output: PathBuf,
        /// Enable hard export mode
        #[arg(long)]
        hard: bool,
    },

    /// Save the catalog to a JSON file
    #[command(name = "save")]
    Save {
        /// Output file path
        #[arg(long)]
        output: PathBuf,
        /// Enable hard export mode
        #[arg(long)]
        hard: bool,
    },

    /// Add a tag to matching media
    #[command(name = "tag")]
    Tag {
        /// Tag to add
        tag: String,
        /// Search query
        query: String,
    },

    /// Enrich matching media with web data
    #[command(name = "scrap")]
    Scrap {
        /// Search query
        query: String,
    },
}

/// runs a command and returns a catalog when there is one to display
pub fn run(command: &Commands) -> Result<Option<Catalog>, AppError> {
    match command {
        Commands::Scan { path } => {
            let path = path.as_deref().unwrap_or(Path::new("."));
            Ok(Some(scan(path)))
        }
        _ => Err(AppError::NotImplemented),
    }
}
