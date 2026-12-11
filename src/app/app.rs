use std::path::PathBuf;
use std::process::ExitCode;

use super::cli::self;
use super::commands::{Commands, CliArguments, TagAction};
use super::tui;
use crate::enrich::scrap::fill_none_fields;
use crate::error::AppError;
use crate::files::catalog::Catalog;
use crate::scan::scan;
use crate::search::search;
use crate::export::{write2json, write2m3u, write2md, write2csv, load, choose_output};
use crate::enrich::tag::{add_tags, remove_tags};

/// Holds the catalog for an application session.
pub struct App {
    catalog: Option<Catalog>,
    quiet: bool,
}

impl App {
    /// Method to create the App
    pub fn init() -> Self {
        Self { catalog: None, quiet: false }
    }

    /// Starts the interface selected by the parsed arguments.
    pub fn run(&mut self) -> ExitCode {
        let arguments = CliArguments::new();

        let output = 
        if arguments.quiet {
            cli::OutputMode::Quiet
        } else if arguments.verbose {
            cli::OutputMode::Verbose
        } else {
            cli::OutputMode::Normal
        };

        match arguments.command {
            Some(command) => cli::run(self, command, output),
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

    pub fn quiet(&self) -> bool {
        self.quiet
    }
    pub fn set_mode(&mut self, mode: bool) {
        self.quiet = mode;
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

    /// Runs a command and returns the current catalog
    pub fn exec(&mut self, command: Commands) -> Result<Option<&Catalog>, AppError> {
        match command {
            Commands::Scan {path,scrap} => {
                // if the user gives a path of a folder, we pass it to scan
                let folder = match path {
                    Some(p)=>p,
                    // if he didn't give a path, we consider the folder where he is as the folder he wants to scan
                    None => PathBuf::from("."),
                };
                // we call scan, which returns a Result<Catalog, AppError> for this folder
                let mut catalog = scan(&folder, self.quiet)?;
                if scrap{
                    fill_none_fields(&mut catalog, self.quiet);
                };
                // we set the catalog field of App to the catalog we got from scan,
                // so the catalog is moved into the app
                self.catalog = Some(catalog);

                // we save the catalog with Save: no query and no format, so the whole catalog goes to JSON,
                // no output, so it goes to the default file (data dir/medman/catalog.json)
                self.exec(Commands::Save { query: None, from: None, format: None, output: None, hard: false })?;
            }
            Commands::Search { query, scrap } => {
                if self.catalog.is_none() {
                    self.load_catalog(None)?;
                }
                let catalog = self.catalog().ok_or(AppError::NoCatalog)?;
                let mut matches = search(catalog, &query)?;
                if scrap {
                    fill_none_fields(&mut matches, self.quiet);
                }
                self.catalog = Some(matches);
            }
            Commands::Write2Json { query, from, output, hard } => {
                let catalog : Catalog = match from {
                    Some(path) => load(&path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = search(&catalog, &query)?;
                write2json(&matches, &output, hard)?;
                self.catalog = Some(matches);
            }
            Commands::Write2M3u { query, from, output, hard } => {
                let catalog : Catalog = match from {
                    Some(path) => load(&path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = search(&catalog, &query)?;
                write2m3u(&matches, &output, hard)?;
                self.catalog = Some(matches);
            }
            Commands::Write2Md { query, from, output, hard } => {
                let catalog : Catalog = match from {
                    Some(path) => load(&path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = search(&catalog, &query)?;
                write2md(&matches, &output, hard)?;
                self.catalog = Some(matches);
            }
            Commands::Write2Csv { query, from, output, hard } => {
                let catalog : Catalog = match from {
                    Some(path) => load(&path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                let matches = search(&catalog, &query)?;
                write2csv(&matches, &output, hard)?;
                self.catalog = Some(matches);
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
                self.catalog = Some(matches);
            }
            Commands::Tag { action, from } => {
                let mut catalog : Catalog = match &from {
                    Some(path) => load(path)?,
                    None => self.catalog.as_ref().ok_or(AppError::NoCatalog)?.clone(),
                };
                match action {
                    TagAction::Add {query, tag} => add_tags(&mut catalog, &query, &tag)?,
                    TagAction::Remove {query, tag} => remove_tags(&mut catalog, &query, &tag)?,
                }
                if let Some(path) = from {
                    write2json(&catalog, &path, true)?;
                }
                self.catalog = Some(catalog);
            }
        }
        Ok(self.catalog())
    }
}
