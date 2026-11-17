use std::path::Path;
use std::process::ExitCode;

use super::cli::self;
use super::commands::{Commands, CliArguments};
use super::tui;
use crate::error::AppError;
use crate::files::catalog::Catalog;
use crate::scan::scan;

/// Holds the catalog for an application session.
pub struct App {
    catalog: Option<Catalog>,
    command: Option<Commands>,
}

impl App {
    /// Method to create the App
    pub fn init() -> Self {
        Self {
            catalog: None,
            command: CliArguments::new().command,
        }
    }

    /// Starts the interface selected by the parsed arguments.
    pub fn run(&mut self) -> ExitCode {
        match self.command {
            Some(_) => cli::run(self),
            None => tui::run(self)
        }
    }

    /// Runs a command and borrows the catalog held by the app when there is one to display.
    pub fn exec(&mut self) -> Result<Option<&Catalog>, AppError> {
        let command = match &self.command {
            Some(c) => c,
            _ => return Err(AppError::NoCommand)
        };
        match command {
            Commands::Scan { path } => {
                let path = path.as_deref().unwrap_or(Path::new("."));
                self.catalog = Some(scan(path)?);
                Ok(self.catalog.as_ref())
            }
            // TODO: uncomment those branches once the functions are implemented
            // Commands::Search { query } => {
            //     let catalog = self.load_catalog()?;
            //     let matches = search(catalog, query)?;
            //     Ok(Some(matches))
            // }
            // Commands::Write2Md { query, output, hard } => {
            //     let catalog = self.load_catalog()?;
            //     let matches = search(catalog, query)?;
            //     write2md(&matches, output, *hard)?;
            //     Ok(None)
            // }
            // Commands::Write2M3u { query, output, hard } => {
            //     let catalog = self.load_catalog()?;
            //     let matches = search(catalog, query)?;
            //     write2m3u(&matches, output, *hard)?;
            //     Ok(None)
            // }
            // Commands::Write2Json { query, output, hard } => {
            //     let catalog = self.load_catalog()?;
            //     let matches = search(catalog, query)?;
            //     write2json(&matches, output, *hard)?;
            //     Ok(None)
            // }
            // Commands::Save { output, hard } => {
            //     let catalog = self.load_catalog()?;
            //     save(catalog, output, *hard)?;
            //     Ok(None)
            // }
            // Commands::Tag { tag, query } => {
            //     let catalog = self.load_catalog()?;
            //     tag(catalog, query, tag)?;
            //     Ok(None)
            // }
            // Commands::Scrap { query } => {
            //     let catalog = self.load_catalog()?;
            //     scrap(catalog, query)?;
            //     Ok(None)
            // }
            _ => Err(AppError::NotImplemented),
        }
    }
}
