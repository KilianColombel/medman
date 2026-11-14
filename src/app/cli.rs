use super::Commands;
use crate::files::catalog::Catalog;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    about = "Manage a collection of media files",
    long_about = "Manage a collection of media files"
)]
pub struct CliArguments {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

impl CliArguments {
    pub fn new() -> CliArguments {
        CliArguments::parse()
    }
}

/// Displays a successful command result in the terminal
pub fn display_result(result: &Option<Catalog>) {
    match result {
        Some(catalog) => {
            for music_file in &catalog.music {
                println!("{music_file:?}");
            }
        }
        None => println!("Command completed"),
    }
}
