use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
pub struct CliArguments {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

impl CliArguments {
    pub fn new() -> CliArguments {
        CliArguments::parse()
    }
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Scan {
        #[arg(long)]
        path: Option<PathBuf>,
    },
}
