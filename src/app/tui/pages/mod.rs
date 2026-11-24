mod form;
mod menu;
mod result;

use ratatui::{Frame, layout::Rect};

use super::input::Action;
use crate::app::{App, Commands};
use crate::error::AppError;
use crate::files::catalog::Catalog;
use form::{FormPage, FormSubmission};
use menu::MenuPageState;
use result::ResultPageState;

/// The active screen and the state it needs across frames.
pub enum Page {
    Menu(MenuPageState),
    Form(FormPage),
    Result(ResultPageState),
}

impl Page {
    pub fn menu() -> Self {
        Self::Menu(MenuPageState::new())
    }

    fn results() -> Self {
        Self::Result(ResultPageState::new())
    }

    /// Goes back to the menu in Form or Result
    /// Returns true if the application should exit in Menu
    pub fn back(&mut self) -> bool {
        match self {
            Self::Menu(_) => return true,
            Self::Form(_) => *self = Self::menu(),
            Self::Result(_) => *self = Self::menu(), 
        }

        false
    }

    /// Handles navigation for the active page
    pub fn update(&mut self, action: Action, app: &mut App) {
        match self {
            Self::Result(state) => state.update(action),
            Self::Menu(state) => {
                if let Some(form) = state.update(action) {
                    *self = Self::Form(form); // Selects the correct form to display if chosen
                }
            }
            Self::Form(state) => {
                if let Some(submission) = state.update(action) {
                    match execute(app, submission) {
                        Ok(status) => *self = Self::results(),
                        Err(error) => state.show_error(error.to_string()),
                    }
                }
            }
        }
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, catalog: Option<&Catalog>) {
        match self {
            Self::Result(state) => state.render(frame, area, catalog),
            Self::Menu(state) => state.render(frame, area),
            Self::Form(state) => state.render(frame, area),
        }
    }
}

// TODO: create error page for error messages in red
/// Runs the form submission and returns the message shown above the results
fn execute(app: &mut App, submission: FormSubmission) -> Result<(), AppError> {
    let command = match submission {
        FormSubmission::Command(command) => command,
        FormSubmission::Load(path) => {
            app.load_catalog(path)?;
            return Ok(());
        }
    };

    match app.exec(command) {
        Ok(_) => Ok(()),
        // Keep the form-to-result flow usable until these commands are implemented.
        Err(AppError::NotImplemented) => Ok(()),
        Err(error) => Err(error),
    }
}
