use std::path::Path;
use std::process::ExitCode;

use super::cli::{self, CliArguments};
use super::commands::Commands;
use super::tui;
use crate::error::AppError;
use crate::files::catalog::Catalog;
use crate::scan::scan;
use crate::export::{write2json, write2m3u, write2md, write2csv, load, choose_output};

/// Holds the catalog for an application session.
pub struct App {
    catalog: Option<Catalog>,
}

impl App {
    /// Method to create the App
    pub fn init() -> Self {
        App { catalog: None }
    }

    /// Starts the interface selected by the parsed arguments.
    pub fn run(&mut self, args: &CliArguments) -> ExitCode {
        match &args.command {
            Some(command) => cli::run(self, command),
            None => tui::run(self),
        }
    }

    /// Runs a command and returns a catalog when there is one to display
    pub fn exec(&mut self, command: &Commands) -> Result<Option<Catalog>, AppError> {
        match command {
            Commands::Scan { path } => {
                let path = path.as_deref().unwrap_or(Path::new("."));
                let catalog = scan(path);
                self.catalog = Some(catalog.clone());
                Ok(Some(catalog))
            }
            Commands::Write2Json { query, from, output, hard } => {
                let catalog : Catalog = match from {
                    Some(path) => load(path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = search(&catalog, query)?;
                write2json(&matches, output, *hard)?;
                Ok(None)
            }
            Commands::Write2M3u { query, from, output, hard } => {
                let catalog : Catalog = match from {
                    Some(path) => load(path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = search(&catalog, query)?;
                write2m3u(&matches, output, *hard)?;
                Ok(None)
            }
            Commands::Write2Md { query, from, output, hard } => {
                let catalog : Catalog = match from {
                    Some(path) => load(path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = search(&catalog, query)?;
                write2md(&matches, output, *hard)?;
                Ok(None)
            }
            Commands::Write2Csv { query, from, output, hard } => {
                let catalog : Catalog = match from {
                    Some(path) => load(path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = search(&catalog, query)?;
                write2csv(&matches, output, *hard)?;
                Ok(None)
            }
            Commands::Save { query, from, format, output, hard} => {
                let catalog : Catalog = match from {
                    Some(path) => load(path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = match query {
                    Some(q) => search(&catalog, q)?,
                    None => catalog,
                };
                let (path, fmt) = choose_output(*format, output.as_deref())?;
                fmt.write(&matches, &path, *hard)?;
                Ok(None)
            }
            // TODO: uncomment those branches once the functions are implemented
            // Commands::Search { query } => {
            //     let catalog = self.load_catalog()?;
            //     let matches = search(catalog, query)?;
            //     Ok(Some(matches))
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
