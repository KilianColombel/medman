mod fields;

use super::super::input::Action;
use crate::{
    app::{App, Commands, commands::TagAction},
    error::AppError,
    export::ExportFormat,
};
use fields::Field;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    widgets::{Block, BorderType, Padding},
};
use std::path::Path;
use std::cmp::min;

#[derive(Clone, Copy)]
pub enum FormKind {
    Scan,
    Search,
    Tag,
    Save,
    Load,
    Exit,
}

impl FormKind {
    pub fn options() -> [Self; 6] {
        [
            Self::Scan,
            Self::Search,
            Self::Tag,
            Self::Save,
            Self::Load,
            Self::Exit,
        ]
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Scan => "Scan",
            Self::Search => "Search",
            Self::Tag => "Tag",
            Self::Save => "Save",
            Self::Load => "Load",
            Self::Exit => "Exit",
        }
    }
}

pub struct FormPage {
    kind: FormKind,
    active: usize,
    path: String,
    query: String,
    scrap: bool,
    tag: String,
    remove_tag: bool,
    format: ExportFormat,
    overwrite: bool,
    confirm_exit: bool,
}

pub enum FormOutcome {
    Results,
    Stay,
    Exit,
}

impl FormPage {
    pub fn new(kind: FormKind) -> Self {
        Self {
            kind,
            active: 0,
            path: String::new(),
            query: String::new(),
            scrap: false,
            tag: String::new(),
            remove_tag: false,
            format: ExportFormat::Json,
            overwrite: false,
            confirm_exit: false,
        }
    }

    /// Fields borrow the named values used by submit, in their display order.
    fn fields(&mut self) -> Vec<Field<'_>> {
        match self.kind {
            FormKind::Scan => vec![
                Field::Text("Directory", &mut self.path, "."),
                Field::Checkbox("Scrap", &mut self.scrap),
            ],
            FormKind::Load => vec![Field::Text("Catalog", &mut self.path, "")],
            FormKind::Search => vec![
                Field::Text("Query", &mut self.query, ""),
                Field::Checkbox("Scrap", &mut self.scrap),
            ],
            FormKind::Tag => vec![
                Field::Text("Query", &mut self.query, ""),
                Field::Text("Tag", &mut self.tag, ""),
                Field::Checkbox("Remove tag", &mut self.remove_tag),
                Field::Text(
                    "Catalog to update (optional)",
                    &mut self.path,
                    "Current or default catalog",
                ),
            ],
            FormKind::Save => vec![
                Field::Format(&mut self.format),
                Field::Text("Query", &mut self.query, ""),
                Field::Text("Output", &mut self.path, ""),
                Field::Checkbox("Overwrite", &mut self.overwrite),
            ],
            FormKind::Exit => vec![Field::Checkbox("Confirm exit", &mut self.confirm_exit)],
        }
    }

    pub fn update(&mut self, action: Action) {
        let active = self.active;
        let size = self.fields().len() - 1;
        match action {
            Action::Up => self.active = active.saturating_sub(1),
            Action::Down => self.active = min(size, active + 1),
            Action::Character(_) | Action::Backspace | Action::Left | Action::Right => {
                if let Some(field) = self.fields().get_mut(active) {
                    field.update(action);
                }
            }
            _ => {}
        }
    }

    pub fn submit(&self, app: &mut App) -> Result<FormOutcome, AppError> {
        match self.kind {
            FormKind::Scan => self.submit_scan(app),
            FormKind::Load => self.submit_load(app),
            FormKind::Search => self.submit_search(app),
            FormKind::Tag => self.submit_tag(app),
            FormKind::Save => self.submit_save(app),
            FormKind::Exit => self.submit_exit(app),
        }
    }

    fn path(&self) -> Option<&Path> {
        if !self.path.is_empty() {
            Some(Path::new(&self.path))
        } else {
            None
        }
    }

    fn submit_scan(&self, app: &mut App) -> Result<FormOutcome, AppError> {
        app.exec(Commands::Scan {
            path: self.path().map(|x| Path::to_owned(x)),
            scrap: self.scrap,
        })?;
        Ok(FormOutcome::Results)
    }

    fn submit_load(&self, app: &mut App) -> Result<FormOutcome, AppError> {
        app.load_catalog(self.path().map(|x| Path::to_owned(x)))?;
        Ok(FormOutcome::Results)
    }

    fn submit_search(&self, app: &mut App) -> Result<FormOutcome, AppError> {
        if app.catalog().is_none() {
            app.load_catalog(None)?;
        }
        app.exec(Commands::Search {
            query: self.query.clone(),
            scrap: self.scrap,
        })?;
        Ok(FormOutcome::Results)
    }

    fn submit_tag(&self, app: &mut App) -> Result<FormOutcome, AppError> {
        let query = self.query.clone();
        let tag = self.tag.clone();
        let action = if self.remove_tag {
            TagAction::Remove { query, tag }
        } else {
            TagAction::Add { query, tag }
        };
        app.exec(Commands::Tag {
            action,
            from: self.path().map(Path::to_owned),
        })?;
        Ok(FormOutcome::Results)
    }

    fn submit_save(&self, app: &mut App) -> Result<FormOutcome, AppError> {
        app.exec(Commands::Save {
            query: (!self.query.trim().is_empty()).then(|| self.query.clone()),
            from: None,
            format: Some(self.format),
            output: self.path().map(|x| Path::to_owned(x)),
            hard: self.overwrite,
        })?;
        Ok(FormOutcome::Results)
    }

    fn submit_exit(&self, _app: &mut App) -> Result<FormOutcome, AppError> {
        if self.confirm_exit {
            Ok(FormOutcome::Exit)
        } else {
            Ok(FormOutcome::Stay)
        }
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(format!(" {} ", self.kind.title()))
            .padding(Padding::horizontal(1));
        let fields_area = block.inner(area);
        frame.render_widget(block, area);
        self.render_fields(frame, fields_area);
    }

    fn render_fields(&mut self, frame: &mut Frame, area: Rect) {
        let active = self.active;
        let fields = self.fields();
        let areas = Layout::vertical(vec![Constraint::Length(3); fields.len()]).split(area);

        for i in 0..fields.len() {
            frame.render_widget(fields[i].render(i == active), areas[i]);
        }
    }
}
