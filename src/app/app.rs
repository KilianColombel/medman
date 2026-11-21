use std::path::PathBuf;
use std::process::ExitCode;

use super::cli::self;
use super::commands::{Commands, CliArguments};
use super::tui;
use crate::error::AppError;
use crate::files::catalog::{self, Catalog};
use crate::scan::scan;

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
            None => match tui::run(self) {
                Ok(()) => ExitCode::SUCCESS,
                _ => ExitCode::FAILURE
            }
        }
    }

    /// Catalog getter for app
    pub fn catalog(&self) -> Option<&Catalog> {
        self.catalog.as_ref()
    }

    /// Runs a command and borrows the catalog held by the app when there is one to display.
    pub fn exec(&mut self, command: Commands) -> Result<Option<&Catalog>, AppError> {
        match command {
            Commands::Scan {path} => {
                // if the user gives a path of a folder, we pass it to scan
                let folder = match path {
                    Some(p)=>p,
                    // if he didn't give a path, we consider the folder where he is as the folder he wants to scan
                    None => PathBuf::from("."),
                };
                // we call scan, which returns a Result<Catalog, AppError> for this folder
                let catalog = match scan(&folder) {
                    Ok(c) => Some(c) ,
                    Err(e) => return Err(e),
                };

                //normally we should call here write2json ,not done for now 

                // we set the catalog field of App to the catalog we got from scan, with all the information
                self.catalog = catalog;
                // exec should return a Result<Option<&Catalog>, AppError>, that's why I added as_ref()                
                Ok(self.catalog.as_ref())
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
