use std::process::ExitCode;

use super::{App, commands::Commands};
use crate::{error::AppError, export::choose_output, files::catalog::Catalog};

/// Runs a CLI command, prints the outcome and returns the process exit code.
pub fn run(app: &mut App, command: Commands) -> ExitCode {
    match execute(app, command) {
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

fn execute(app: &mut App, mut command: Commands) -> Result<Option<&Catalog>, AppError> {
    match &mut command {
        Commands::Tag { from, .. } if from.is_none() => {
            let (path, _) = choose_output(None, None)?;
            *from = Some(path);
        }
        Commands::Search { .. } | Commands::Save { from: None, .. } if app.catalog().is_none() => {
            app.load_catalog(None)?;
        }
        _ => {}
    }
    
    app.exec(command)
}

/// Displays a successful command result in the terminal
pub fn display_result(result: Option<&Catalog>) {
    match result {
        Some(catalog) => {
            println!("{catalog}");
        }
        None => println!("Command completed"),
    }
}
