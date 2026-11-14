use super::Commands;
use crate::files::catalog::Catalog;
use clap::{
    Parser,
    error::{ContextKind, ErrorKind},
};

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
        match CliArguments::try_parse() {
            Ok(arguments) => arguments,
            Err(error) => {
                if error.kind() == ErrorKind::InvalidSubcommand {
                    if let Some(command) = error.get(ContextKind::InvalidSubcommand) {
                        eprintln!("{command} not recognized");
                        std::process::exit(2);
                    }
                }
                error.exit()
            }
        }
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
