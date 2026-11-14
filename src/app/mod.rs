use clap::Subcommand;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use self::cli::{CliArguments, display_result};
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
/// $ medman write2json 'artist:"Fleetwood Mac"' --output catalog.json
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
        #[arg(long, default_value = "output.md")]
        output: PathBuf,
        /// Rewrite the entire output file
        #[arg(long)]
        hard: bool,
    },

    /// Export matching media to an M3U playlist
    #[command(name = "write2m3u")]
    Write2M3u {
        /// Search query
        query: String,
        /// Output file path
        #[arg(long, default_value = "playlist.m3u")]
        output: PathBuf,
        /// Rewrite the entire output file
        #[arg(long)]
        hard: bool,
    },

    /// Write the catalog to a JSON file
    #[command(name = "write2json")]
    Write2Json {
        /// Search query
        query: String,
        /// Output file path
        #[arg(long, default_value = "catalog.json")]
        output: PathBuf,
        /// Rewrite the entire output file
        #[arg(long)]
        hard: bool,
    },

    /// Save the catalog to a JSON file
    #[command(name = "save")]
    Save {
        /// Output file path
        #[arg(long, default_value = "save/catalog.json")]
        output: PathBuf,
        /// Rewrite the entire output file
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

impl Commands {
    /// Returns the name used to invoke the command
    pub fn name(&self) -> &'static str {
        match self {
            Self::Scan { .. } => "scan",
            Self::Search { .. } => "search",
            Self::Write2Md { .. } => "write2md",
            Self::Write2M3u { .. } => "write2m3u",
            Self::Write2Json { .. } => "write2json",
            Self::Save { .. } => "save",
            Self::Tag { .. } => "tag",
            Self::Scrap { .. } => "scrap",
        }
    }
}

/// Holds the catalog for an application session.
pub struct App {
    catalog: Option<Catalog>,
}

impl App {
    /// Method to create the App
    pub fn init() -> Self {
        App { catalog: None }
    }

    /// Runs the application with the parsed arguments and returns its exit status.
    pub fn run(&mut self, args: &CliArguments) -> ExitCode {
        match &args.command {
            Some(command) => match self.exec(command) {
                Ok(result) => {
                    display_result(&result);
                    ExitCode::SUCCESS
                }
                Err(AppError::NotImplemented) => {
                    eprintln!("{} not implemented yet", command.name());
                    ExitCode::FAILURE
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::FAILURE
                }
            },
            None => {
                println!("Interactive interface not implemented yet");
                ExitCode::SUCCESS
            }
        }
    }

    /// Runs a command and returns a catalog when there is one to display
    pub fn exec(&mut self, command: &Commands) -> Result<Option<Catalog>, AppError> {
        match command {
            Commands::Scan { path } => {
                let path = path.as_deref().unwrap_or(Path::new("."));
                let catalog = scan(path);
                self.catalog = Some(catalog.clone());
                Ok(Some(catalog))
            }
            // TODO: uncomment those branches once the functions are implemented
            // Commands::Search { query } => {
            //     let catalog = self.load_catalog()?;
            //     let matches = search(catalog, query)?;
            //     Ok(Some(matches))
            // }
            // Commands::Write2Md { query, output, hard } => {
            //     let catalog = self.load_catalog()?;
            //     let matches = search(catalog, query)?;
            //     write2md(&matches, output, *hard)?;
            //     Ok(None)
            // }
            // Commands::Write2M3u { query, output, hard } => {
            //     let catalog = self.load_catalog()?;
            //     let matches = search(catalog, query)?;
            //     write2m3u(&matches, output, *hard)?;
            //     Ok(None)
            // }
            // Commands::Write2Json { query, output, hard } => {
            //     let catalog = self.load_catalog()?;
            //     let matches = search(catalog, query)?;
            //     write2json(&matches, output, *hard)?;
            //     Ok(None)
            // }
            // Commands::Save { output, hard } => {
            //     let catalog = self.load_catalog()?;
            //     save(catalog, output, *hard)?;
            //     Ok(None)
            // }
            // Commands::Tag { tag, query } => {
            //     let catalog = self.load_catalog()?;
            //     tag(catalog, query, tag)?;
            //     Ok(None)
            // }
            // Commands::Scrap { query } => {
            //     let catalog = self.load_catalog()?;
            //     scrap(catalog, query)?;
            //     Ok(None)
            // }
            _ => Err(AppError::NotImplemented),
        }
    }
}
