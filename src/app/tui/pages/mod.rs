mod form;
mod menu;
mod result;

use ratatui::{Frame, layout::Rect};

use super::input::Action;
use crate::files::catalog::Catalog;
use form::FormPageState;
use menu::MenuPageState;
use result::ResultPageState;

/// The active screen and the state it needs across frames.
pub enum Page {
    Menu(MenuPageState),
    Form(FormPageState),
    Result(ResultPageState),
}

impl Page {
    pub fn menu() -> Self {
        Self::Menu(MenuPageState::new())
    }

    pub fn results() -> Self {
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
    pub fn update(&mut self, action: Action) {
        match self {
            Self::Result(state) => state.update(action),
            Self::Menu(state) => {
                if let Some(form) = state.update(action) {
                    *self = Self::Form(form); // Selects the correct form to display if chosen
                }
            }
            Self::Form(state) => {
                if state.update(action) {
                    *self = Self::results(); // Displays result from command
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
