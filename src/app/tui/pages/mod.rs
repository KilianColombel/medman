mod result;

use ratatui::{Frame, layout::Rect};

use super::input::Action;
use crate::files::catalog::Catalog;
use result::ResultPageState;

/// The active screen and the state it needs across frames.
pub enum Page {
    Menu,
    Form,
    Result(ResultPageState),
}

impl Page {
    pub fn results() -> Self {
        Self::Result(ResultPageState::new())
    }

    /// Handles navigation for the active page
    pub fn update(&mut self, action: Action) {
        match self {
            Self::Result(state) => state.update(action),
            Self::Menu => {},
            Self::Form => {},
        }
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, catalog: Option<&Catalog>) {
        match self {
            Self::Result(state) => state.render(frame, area, catalog),
            Self::Menu => {},
            Self::Form => {},
        }
    }
}

