use std::path::PathBuf;
use std::process::ExitCode;

use super::cli::self;
use super::commands::{Commands, CliArguments, TagAction};
use super::tui;
use crate::error::AppError;
use crate::files::catalog::Catalog;
use crate::scan::scan;
use crate::export::{write2json, write2m3u, write2md, write2csv, load, choose_output};
use crate::enrich::tag::{add_tags, remove_tags};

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

    /// Loads a JSON catalog for the TUI session
    pub fn load_catalog(&mut self, path: Option<PathBuf>) -> Result<(), AppError> {
        let path = match path {
            Some(path) => path,
            None => choose_output(None, None)?.0,
        };
        self.catalog = Some(load(&path)?);
        Ok(())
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
                let catalog = scan(&folder)?;
                
                // we set the catalog field of App to the catalog we got from scan,
                // so the catalog is moved into the app
                self.catalog = Some(catalog);

                // we save the catalog with Save: no query and no format, so the whole catalog goes to JSON,
                // no output, so it goes to the default file (data dir/medman/catalog.json),
                // hard: true, so the old file is overwritten
                self.exec(Commands::Save { query: None, from: None, format: None, output: None, hard: true })?;

                // exec returns Result<Option<&Catalog>, AppError>, that's why we use as_ref()
                Ok(self.catalog.as_ref())
            }
            Commands::Search { query } => {
                Err(AppError::NotImplemented)
            }
            Commands::Write2Json { query, from, output, hard } => {
                let catalog : Catalog = match from {
                    Some(path) => load(&path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = search(&catalog, &query)?;
                write2json(&matches, &output, hard)?;
                Ok(None)
            }
            Commands::Write2M3u { query, from, output, hard } => {
                let catalog : Catalog = match from {
                    Some(path) => load(&path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = search(&catalog, &query)?;
                write2m3u(&matches, &output, hard)?;
                Ok(None)
            }
            Commands::Write2Md { query, from, output, hard } => {
                let catalog : Catalog = match from {
                    Some(path) => load(&path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = search(&catalog, &query)?;
                write2md(&matches, &output, hard)?;
                Ok(None)
            }
            Commands::Write2Csv { query, from, output, hard } => {
                let catalog : Catalog = match from {
                    Some(path) => load(&path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = search(&catalog, &query)?;
                write2csv(&matches, &output, hard)?;
                Ok(None)
            }
            Commands::Save { query, from, format, output, hard} => {
                let catalog : Catalog = match from {
                    Some(path) => load(&path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = match query {
                    Some(q) => search(&catalog, &q)?,
                    None => catalog,
                };
                let (path, fmt) = choose_output(format, output.as_deref())?;
                fmt.write(&matches, &path, hard)?;
                Ok(None)
            }
            Commands::Tag { action, from } => {
                let mut catalog : Catalog = match from {
                    Some(path) => load(&path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                match action {
                    TagAction::Add {query, tag} => add_tags(&mut catalog, &query, &tag)?,
                    TagAction::Remove {query, tag} => remove_tags(&mut catalog, &query, &tag)?,
                }
                Ok(None)
            }
            Commands::Scrap { query } => {
                Err(AppError::NotImplemented)
            }
        }
    }
}

/// Temporary search: returns the whole catalog without filtering.
// TODO: remove when the real search is implemented
fn search(catalog: &Catalog, _query: &str) -> Result<Catalog, AppError> {
    Ok(catalog.clone())
}
