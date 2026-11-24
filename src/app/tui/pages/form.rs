mod fields;

use std::path::PathBuf;

use clap::ValueEnum;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, BorderType, List, ListState, Paragraph, Wrap},
};

use self::fields::{FormElem, FormValue};
use super::super::input::Action;
use crate::app::Commands;
use crate::export::ExportFormat;

// ---------------- form states ---------------------

pub enum FormPage {
    ScanFormPage(ScanFormPageState),
    SearchFormPage(SearchFormPageState),
    ExportFormPage(ExportFormPageState),
    SaveFormPage(SaveFormPageState),
    LoadFormPage(LoadFormPageState),
    TagFormPage(TagFormPageState),
    ScrapFormPage(ScrapFormPageState),
}

pub struct ScanFormPageState(FormPageState);
pub struct SearchFormPageState(FormPageState);
pub struct ExportFormPageState(FormPageState);
pub struct SaveFormPageState(FormPageState);
pub struct LoadFormPageState(FormPageState);
pub struct TagFormPageState(FormPageState);
pub struct ScrapFormPageState(FormPageState);

/// State shared by all seven forms across frames
struct FormPageState {
    elems: Vec<FormElem>,
    active: usize,
    title: String,
    error: Option<String>,
}

impl FormPageState {
    fn new(title: &str, elems: Vec<FormElem>) -> Self {
        Self {
            elems,
            active: 0,
            title: title.into(),
            error: None,
        }
    }
}

/// Load is available from the TUI without being a CLI command
pub enum FormSubmission {
    Command(Commands),
    Load(Option<PathBuf>),
}

impl FormPage {
    pub fn scan() -> Self {
        Self::ScanFormPage(ScanFormPageState(FormPageState::new(
            "Scan",
            vec![FormElem::text(
                "Directory",
                ".",
                "Directory to scan. Defaults to the current directory.",
            )],
        )))
    }

    pub fn search() -> Self {
        Self::SearchFormPage(SearchFormPageState(FormPageState::new(
            "Search",
            vec![query_field("Query to match against the current catalog.")],
        )))
    }

    pub fn export() -> Self {
        Self::ExportFormPage(ExportFormPageState(FormPageState::new(
            "Write",
            vec![
                query_field("Exports the whole catalog until query filtering is available."),
                format_field(),
                FormElem::text(
                    "Output",
                    "",
                    "Leave blank to use the format's default filename in the current directory.",
                ),
                overwrite_field(),
            ],
        )))
    }

    pub fn save() -> Self {
        Self::SaveFormPage(SaveFormPageState(FormPageState::new(
            "Save",
            vec![
                query_field("Saves the whole catalog until query filtering is available."),
                format_field(),
                FormElem::text(
                    "Output",
                    "",
                    "Leave blank to save in the Medman user data directory.",
                ),
                overwrite_field(),
            ],
        )))
    }

    pub fn load() -> Self {
        Self::LoadFormPage(LoadFormPageState(FormPageState::new(
            "Load",
            vec![FormElem::text(
                "Catalog",
                "",
                "JSON catalog to load. Leave blank to open the saved user catalog.",
            )],
        )))
    }

    pub fn tag() -> Self {
        Self::TagFormPage(TagFormPageState(FormPageState::new(
            "Tag",
            vec![
                query_field("Query to select the media to tag."),
                FormElem::text("Tag", "", "Tag to add to the matching media."),
            ],
        )))
    }

    pub fn scrap() -> Self {
        Self::ScrapFormPage(ScrapFormPageState(FormPageState::new(
            "Scrap",
            vec![query_field("Query to select the media to enrich.")],
        )))
    }

    /// Builds the command using the values of the current form
    fn accept(&self) -> Result<FormSubmission, &'static str> {
        use FormValue::{Boolean, Choice, Text};

        let values: Vec<_> = self.state().elems.iter().map(FormElem::accept).collect();
        let command = match (self, values.as_slice()) {
            (Self::ScanFormPage(_), [Text(path)]) => Commands::Scan {
                path: optional_path(path),
            },
            (Self::SearchFormPage(_), [Text(query)]) => Commands::Search {
                query: required_query(query)?,
            },
            (
                Self::ExportFormPage(_),
                [Text(query), Choice(format), Text(output), Boolean(hard)],
            ) => export_command(query, export_format(format), optional_path(output), *hard),
            (Self::SaveFormPage(_), [Text(query), Choice(format), Text(output), Boolean(hard)]) => {
                Commands::Save {
                    query: (!query.trim().is_empty()).then(|| (*query).to_owned()),
                    from: None,
                    format: Some(export_format(format)),
                    output: optional_path(output),
                    hard: *hard,
                }
            }
            (Self::LoadFormPage(_), [Text(path)]) => {
                return Ok(FormSubmission::Load(optional_path(path)));
            }
            (Self::TagFormPage(_), [Text(query), Text(tag)]) => {
                let query = required_query(query)?;
                if tag.trim().is_empty() {
                    return Err("Enter a tag.");
                }
                Commands::Tag {
                    query,
                    tag: (*tag).to_owned(),
                }
            }
            (Self::ScrapFormPage(_), [Text(query)]) => Commands::Scrap {
                query: required_query(query)?,
            },
            _ => unreachable!("form fields must match the command"),
        };

        Ok(FormSubmission::Command(command))
    }

    /// Moves between fields or submits the active form with Enter
    pub fn update(&mut self, action: Action) -> Option<FormSubmission> {
        match action {
            Action::Up => self.previous(),
            Action::Down => self.next(),
            Action::Accept => match self.accept() {
                Ok(submission) => return Some(submission),
                Err(error) => self.show_error(error.to_owned()),
            },
            Action::Character(_) | Action::Backspace | Action::Left | Action::Right => {
                let state = self.state_mut();
                state.error = None;
                state.elems[state.active].update(action);
            }
            _ => (),
        }

        None
    }

    pub fn show_error(&mut self, error: String) {
        self.state_mut().error = Some(error);
    }

    /// Draws the field list, the selected field's description and the controls
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let state = self.state();
        let [fields_area, help_area] = Layout::vertical([
            Constraint::Min(0),
            Constraint::Length(2),
        ])
        .areas(area);

        let list = List::new(state.elems.iter().map(FormElem::render))
            .block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .title(format!(" {} ", state.title)),
            )
            .highlight_symbol("› ")
            .highlight_style(Style::new().reversed());
        let mut list_state = ListState::default().with_selected(Some(state.active));
        frame.render_stateful_widget(list, fields_area, &mut list_state);

        let help = match state.error.as_deref() {
            Some(error) => Paragraph::new(error).style(Style::new().fg(Color::Red)),
            None => Paragraph::new(state.elems[state.active].description()),
        };
        frame.render_widget(help.wrap(Wrap { trim: true }), help_area);
    }

    fn next(&mut self) {
        let state = self.state_mut();
        state.active = (state.active + 1).min(state.elems.len() - 1);
    }

    fn previous(&mut self) {
        let state = self.state_mut();
        state.active = state.active.saturating_sub(1);
    }

    fn state(&self) -> &FormPageState {
        match self {
            Self::ScanFormPage(ScanFormPageState(state))
            | Self::SearchFormPage(SearchFormPageState(state))
            | Self::ExportFormPage(ExportFormPageState(state))
            | Self::SaveFormPage(SaveFormPageState(state))
            | Self::LoadFormPage(LoadFormPageState(state))
            | Self::TagFormPage(TagFormPageState(state))
            | Self::ScrapFormPage(ScrapFormPageState(state)) => state,
        }
    }

    fn state_mut(&mut self) -> &mut FormPageState {
        match self {
            Self::ScanFormPage(ScanFormPageState(state))
            | Self::SearchFormPage(SearchFormPageState(state))
            | Self::ExportFormPage(ExportFormPageState(state))
            | Self::SaveFormPage(SaveFormPageState(state))
            | Self::LoadFormPage(LoadFormPageState(state))
            | Self::TagFormPage(TagFormPageState(state))
            | Self::ScrapFormPage(ScrapFormPageState(state)) => state,
        }
    }
}

// ---------------- shared fields ---------------------

fn query_field(description: &str) -> FormElem {
    FormElem::text("Query", "", description)
}

fn format_field() -> FormElem {
    FormElem::choice(
        "Format",
        &["JSON", "Markdown", "M3U", "CSV"],
        "File format. Use Left or Right to change it.",
    )
}

fn overwrite_field() -> FormElem {
    FormElem::boolean(
        "Overwrite",
        "Replace the existing file. Use Left, Right or Space to toggle.",
    )
}

fn optional_path(value: &str) -> Option<PathBuf> {
    (!value.is_empty()).then(|| PathBuf::from(value))
}

fn required_query(query: &str) -> Result<String, &'static str> {
    if query.trim().is_empty() {
        return Err("Enter a search query.");
    }

    Ok(query.to_owned())
}

fn export_format(choice: &str) -> ExportFormat {
    ExportFormat::from_str(choice, true).expect("form must use a supported export format")
}

/// Selects the write command and uses its default filename when none was entered
fn export_command(
    query: &str,
    format: ExportFormat,
    output: Option<PathBuf>,
    hard: bool,
) -> Commands {
    let query = query.to_owned();
    let from = None;

    match format {
        ExportFormat::Json => Commands::Write2Json {
            query,
            from,
            output: output.unwrap_or_else(|| "catalog.json".into()),
            hard,
        },
        ExportFormat::Markdown => Commands::Write2Md {
            query,
            from,
            output: output.unwrap_or_else(|| "output.md".into()),
            hard,
        },
        ExportFormat::M3u => Commands::Write2M3u {
            query,
            from,
            output: output.unwrap_or_else(|| "playlist.m3u".into()),
            hard,
        },
        ExportFormat::Csv => Commands::Write2Csv {
            query,
            from,
            output: output.unwrap_or_else(|| "catalog.csv".into()),
            hard,
        },
    }
}
