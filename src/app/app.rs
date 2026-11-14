use std::path::Path;
use std::process::ExitCode;

use super::cli::{CliArguments, display_result};
use super::commands::Commands;
use crate::error::AppError;
use crate::files::catalog::Catalog;
use crate::scan::scan;

/// Holds the catalog for an application session.
pub struct App {
    catalog: Option<Catalog>,
}

impl App {
    /// Method to create the App
    pub fn init() -> Self {
        App { catalog: None }
    }

    /// Runs the application with the parsed arguments and returns its exit status.
    pub fn run(&mut self, args: &CliArguments) -> ExitCode {
        match &args.command {
            Some(command) => match self.exec(command) {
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
            },
            None => {
                println!("Interactive interface not implemented yet");
                ExitCode::SUCCESS
            }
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
