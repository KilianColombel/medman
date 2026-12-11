use clap::Subcommand;
use std::path::PathBuf;
use clap::{CommandFactory, Parser};
use crate::export::ExportFormat;

#[derive(Debug, Parser)]
#[command(
    about = "Manage a collection of media files",
    long_about = "Manage a collection of media files"
)]
pub struct CliArguments {
    #[arg(short, long, global = true, conflicts_with = "quiet")]
    pub verbose: bool,

    #[arg(short, long, global = true, conflicts_with = "verbose")]
    pub quiet: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

impl CliArguments {
    pub fn new() -> Self {
        let arguments = Self::parse();
        if arguments.verbose && arguments.quiet {
            Self::command()
                .error(
                    clap::error::ErrorKind::ArgumentConflict,
                    "--verbose cannot be used with --quiet",
                )
                .exit();
        }
        arguments
    }
}

/// Action possible with tag
#[derive(Debug, Subcommand)]
pub enum TagAction {
    /// Add a tag to the matching media
    Add {
        /// Search query
        query: String,
        /// tag name
        tag: String,
    },
    /// Remove a tag to the matching media
    Remove{
        /// Search query
        query: String,
        /// tag name
        tag: String,
    },
}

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
/// $ medman tag add 'artist:"Fleetwood Mac"' favorite
/// $ medman scan --path ./music --scrap
/// $ medman search 'artist:"Fleetwood Mac"' --scrap
/// ```
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Scan a directory for media files
    #[command(name = "scan")]
    Scan {
        /// Directory to scan (defaults to the current directory)
        #[arg(long)]
        path: Option<PathBuf>,
        /// Fill the missing infos (None) with data from the web.
        ///
        /// With --scrap: after the scan, medman searches the web
        /// to complete the empty fields (title, artist, year...).
        /// Without --scrap: only the metadata stored in the file
        /// (ID3, EXIF...) is used, so some fields can stay None.
        #[arg(long)]
        scrap: bool,
    },

    /// Search the saved catalog
    #[command(name = "search")]
    Search {
        /// Search query
        query: String,
        /// Fill missing metadata on matching tracks using MusicBrainz
        #[arg(long)]
        scrap: bool,
    },

    /// Export matching media to a Markdown file
    #[command(name = "write2md")]
    Write2Md {
        /// Search query
        query: String,
        /// Select the file to load
        #[arg(long)]
        from: Option<PathBuf>,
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
        /// Select the file to load
        #[arg(long)]
        from: Option<PathBuf>,
        /// Output file path
        #[arg(long, default_value = "playlist.m3u")]
        output: PathBuf,
        /// Rewrite the entire output file
        #[arg(long)]
        hard: bool,
    },

    /// WExport matching media to a JSON file
    #[command(name = "write2json")]
    Write2Json {
        /// Search query
        query: String,
        /// Select the file to load
        #[arg(long)]
        from: Option<PathBuf>,
        /// Output file path
        #[arg(long, default_value = "catalog.json")]
        output: PathBuf,
        /// Rewrite the entire output file
        #[arg(long)]
        hard: bool,
    },

    /// Export matching media to a CSV file
    #[command(name = "write2csv")]
    Write2Csv {
        /// Search query
        query: String,
        /// Select the file to load
        #[arg(long)]
        from: Option<PathBuf>,
        /// Output file path
        #[arg(long, default_value = "catalog.csv")]
        output: PathBuf,
        /// Rewrite the entire output file
        #[arg(long)]
        hard: bool,
    },

    /// Save the catalog to a JSON, Markdown or M3U file
    #[command(name = "save")]
    Save {
        /// Search query 
        query: Option<String>,
        /// Select the file to load
        #[arg(long)]
        from: Option<PathBuf>,
        /// Format file type
        #[arg(long)]
        format: Option<ExportFormat>,
        /// Output file path
        #[arg(long)]
        output: Option<PathBuf>,
        /// Rewrite the entire output file
        #[arg(long)]
        hard: bool,
    },

    /// Add or remove a tag to matching media
    #[command(name = "tag")]
    Tag {
        /// TagAction
        #[command(subcommand)]
        action: TagAction,
        /// Select the file to load
        #[arg(long)]
        from: Option<PathBuf>,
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
            Self::Write2Csv { .. } => "write2csv",
            Self::Save { .. } => "save",
            Self::Tag { .. } => "tag",
        }
    }
}
