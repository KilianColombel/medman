use std::process::ExitCode;

use super::App;
use crate::files::catalog::Catalog;
use super::commands::Commands;

/// Runs the command selected by the application and reports its result through the CLI.
pub fn run(app: &mut App, command: Commands) -> ExitCode {
    match app.exec(command) {
        Ok(result) => {
            display_result(result);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Displays a successful command result in the terminal
pub fn display_result(result: Option<&Catalog>) {
    match result {
        Some(catalog) => {
            for music_file in &catalog.music {
                println!("{music_file:?}");
            }
        }
        None => println!("Command completed"),
    }
}
