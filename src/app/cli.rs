use std::process::ExitCode;

use super::{App, Commands};
use crate::error::AppError;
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
    pub fn new() -> Self {
        Self::parse()
    }
}

/// Runs one command and reports its result through the CLI
pub fn run(app: &mut App, command: &Commands) -> ExitCode {
    match app.exec(command) {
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
