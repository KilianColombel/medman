use std::process::ExitCode;

use super::cli::self;
use super::commands::{Commands, CliArguments};
use super::tui;
use crate::error::AppError;
use crate::files::catalog::Catalog;

/// Holds the catalog for an application session.
pub struct App {
    catalog: Option<Catalog>,
}

impl App {
    /// Method to create the App
    pub fn init() -> Self {
        Self { catalog: None }
    }

    /// Starts the interface selected by the parsed arguments.
    pub fn run(&mut self) -> ExitCode {
        match CliArguments::new().command {
            Some(command) => cli::run(self, command),
            None => tui::run(self)
        }
    }

    /// Runs a command and borrows the catalog held by the app when there is one to display.
    pub fn exec(&mut self, command: Commands) -> Result<Option<&Catalog>, AppError> {
        match command {
            Commands::Scan { path } => {
                Err(AppError::NotImplemented)
            }
            Commands::Search { query } => {
                Err(AppError::NotImplemented)
            }
            Commands::Write2Md { query, output, hard } => {
                Err(AppError::NotImplemented)
            }
            Commands::Write2M3u { query, output, hard } => {
                Err(AppError::NotImplemented)
            }
            Commands::Write2Json { query, output, hard } => {
                Err(AppError::NotImplemented)
            }
            Commands::Save { output, hard } => {
                Err(AppError::NotImplemented)
            }
            Commands::Tag { tag, query } => {
                Err(AppError::NotImplemented)
            }
            Commands::Scrap { query } => {
                Err(AppError::NotImplemented)
            }
            _ => Err(AppError::NotImplemented),
        }
    }
}
