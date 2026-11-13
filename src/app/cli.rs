use std::path::PathBuf;
use clap::{Parser, Subcommand};

#[derive(Debug)]
#[derive(Parser)]
pub struct CliArguments {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

impl CliArguments {
    pub fn new() -> CliArguments {
        CliArguments::parse()
    }
}

#[derive(Debug)]
#[derive(Subcommand)]
pub enum Commands {
    Scan {
        #[arg(long)]
        path: Option<PathBuf>,
    },
}
