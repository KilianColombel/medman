use std::path::PathBuf;
use clap::Subcommand;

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
