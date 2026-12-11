use std::process::ExitCode;

use super::{App, commands::Commands};
use crate::{
    error::AppError,
    export::choose_output,
    files::catalog::Catalog,
};

/// Controls the amount of terminal output for a CLI command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    Normal,
    Verbose,
    Quiet,
}

/// Runs a CLI command, prints the outcome and returns the process exit code.
pub fn run(app: &mut App, command: Commands, output: OutputMode) -> ExitCode {
    app.set_mode(output == OutputMode::Quiet);
    match execute(app, command) {
        Ok(result) => {
            display_result(result, output);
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
        Commands::Save { from: None, .. } if app.catalog().is_none() => {
            app.load_catalog(None)?;
        }
        _ => {}
    }

    app.exec(command)
}

/// Displays a successful command result in the terminal
fn display_result(result: Option<&Catalog>, output: OutputMode) {
    match output {
        OutputMode::Quiet => {}
        OutputMode::Verbose => {
            if let Some(catalog) = result {
                println!("{catalog}");
            }
            else { println!("Command finished successfully!") }
        }
        OutputMode::Normal => {
            if let Some(catalog) = result {
                for media in catalog.iter() {
                    println!("{}", media.path().display());
                }
            } 
            else { println!("Command finished successfully!") }
        }
    }
}
