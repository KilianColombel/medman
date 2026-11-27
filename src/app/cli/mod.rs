use std::process::ExitCode;

use super::App;
use crate::files::catalog::Catalog;
use super::commands::Commands;

/// Runs the command selected by the application and reports its result through the CLI.
pub fn run(app: &mut App, command: Commands) -> ExitCode {
    let load_result = if app.catalog().is_none()
        && matches!(command, Commands::Search { .. } | Commands::Save { from: None, .. })
    {
        app.load_catalog(None)
    } else {
        Ok(())
    };
    match load_result.and_then(|()| app.exec(command)) {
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
            println!("{catalog}");
        }
        None => println!("Command completed"),
    }
}
