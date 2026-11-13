use std::path::{Path, PathBuf};
use clap::Subcommand;

use crate::files::catalog::Catalog;
use crate::scan::scan;

pub mod cli;
pub mod tui;

#[derive(Debug)]
#[derive(Subcommand)]
pub enum Commands {
    
    #[command(name = "scan")]
    Scan {
        #[arg(long)]
        path: Option<PathBuf>,
    },

    #[command(name = "search")]
    Search {
        query: String,
    },

    #[command(name = "write2md")]
    Write2Md {
        query: String,
        #[arg(long)]
        output: PathBuf,
    },

    #[command(name = "write2m3u")]
    Write2M3u {
        query: String,
        #[arg(long)]
        output: PathBuf,
    },

    #[command(name = "write2json")]
    Write2Json {
        #[arg(long)]
        output: PathBuf,
    },

    #[command(name = "save")]
    Save {
        #[arg(long)]
        output: PathBuf,
    },

    #[command(name = "tag")]
    Tag {
        tag: String,
        query: String,
    },

    #[command(name = "scrap")]
    Scrap {
        query: String,
    },
}

/// the result of an application command
#[derive(Debug)]
pub enum Response {
    Result(Catalog),
    NotImplemented,
    Error
}

/// executes a command and returns its result to the interface
pub fn run(command: &Commands) -> Response {
    match command {
        Commands::Scan { path } => {
            let path = path.as_deref().unwrap_or(Path::new("."));
            Response::Result(Catalog { music: scan(path) })
        }
        _ => Response::NotImplemented,
    }
}
