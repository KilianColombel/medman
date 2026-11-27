use std::path::PathBuf;
use std::process::ExitCode;

use super::cli::self;
use super::commands::{Commands, CliArguments, TagAction};
use super::tui;
use crate::error::AppError;
use crate::files::catalog::Catalog;
use crate::scan::scan;
use crate::search::search;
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
            Commands::Scan {path,scrap} => {
                // if the user gives a path of a folder, we pass it to scan
                let folder = match path {
                    Some(p)=>p,
                    // if he didn't give a path, we consider the folder where he is as the folder he wants to scan
                    None => PathBuf::from("."),
                };
                // we call scan, which returns a Result<Catalog, AppError> for this folder
                let catalog = scan(&folder)?;
                if scrap{};
                // we set the catalog field of App to the catalog we got from scan,
                // so the catalog is moved into the app
                self.catalog = Some(catalog);

                // we save the catalog with Save: no query and no format, so the whole catalog goes to JSON,
                // no output, so it goes to the default file (data dir/medman/catalog.json),
                // hard: true, so the old file is overwritten
                self.exec(Commands::Save { query: None, from: None, format: None, output: None, hard: true })?;

                // exec returns Result<Option<&Catalog>, AppError>, that's why we use as_ref()
                Ok(self.catalog())
            }
            Commands::Search { query } => {
                let catalog = self.catalog().ok_or(AppError::NoCatalog)?;
                let matches = search(catalog, &query)?;
                self.catalog = Some(matches);
                Ok(self.catalog())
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::musicfile::MusicFile;
    use std::path::Path;

    #[test]
    fn search_replaces_the_session_catalog_and_save_only_filters_its_output() {
        let track = |title: &str, artist: &str| {
            let mut track = MusicFile::new(Path::new(title));
            track.title = Some(title.into());
            track.artist = Some(artist.into());
            track
        };
        let mut app = App {
            catalog: Some(Catalog {
                music: vec![
                    track("Dreams", "Fleetwood Mac"),
                    track("Go Your Own Way", "Fleetwood Mac"),
                    track("Billie Jean", "Michael Jackson"),
                ],
                ..Catalog::default()
            }),
        };

        app.exec(Commands::Search {
            query: "artist:fleetwood".into(),
        })
        .unwrap();
        assert_eq!(app.catalog().unwrap().music.len(), 2);
        assert!(matches!(
            app.exec(Commands::Search {
                query: "artist:".into(),
            }),
            Err(AppError::WrongQuery)
        ));
        assert_eq!(app.catalog().unwrap().music.len(), 2);

        let output = std::env::temp_dir().join(format!("medman-save-{}.json", std::process::id()));
        std::fs::File::create_new(&output).unwrap();
        app.exec(Commands::Save {
            query: Some("title:dreams".into()),
            from: None,
            format: None,
            output: Some(output.clone()),
            hard: true,
        })
        .unwrap();
        let saved = load(&output).unwrap();
        std::fs::remove_file(output).unwrap();

        assert_eq!(saved.music.len(), 1);
        assert_eq!(saved.music[0].title.as_deref(), Some("Dreams"));
        assert_eq!(app.catalog().unwrap().music.len(), 2);
    }
}
