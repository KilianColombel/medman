mod form;
mod menu;
mod result;

use super::input::Action;
use crate::{app::App, files::catalog::Catalog};
use form::{FormOutcome, FormPage};
use menu::MenuPageState;
use ratatui::{Frame, layout::Rect};
use result::ResultPageState;

pub enum Page {
    Menu(MenuPageState),
    Form(FormPage),
    Result(ResultPageState),
}

impl Page {
    pub fn menu() -> Self {
        Self::Menu(MenuPageState::new())
    }

    /// Escape exits from the menu and returns to it from any other page.
    fn back(&mut self) -> bool {
        if matches!(self, Self::Menu(_)) {
            return true;
        }
        *self = Self::menu();
        false
    }

    /// Handles an action and returns true when the user asks to exit.
    pub fn update(&mut self, action: Action, app: &mut App) -> bool {
        if action == Action::Back {
            return self.back();
        }

        match self {
            Self::Menu(menu) => {
                if let Some(form) = menu.update(action) {
                    *self = Self::Form(form);
                }
            }
            Self::Form(form) if action == Action::Accept => match form.submit(app) {
                Ok(FormOutcome::Results) => {
                    *self = Self::Result(ResultPageState::new());
                }
                Ok(FormOutcome::Exit) => return true,
                Ok(FormOutcome::Stay) | Err(_) => {}
            },
            Self::Form(form) => form.update(action),
            Self::Result(state) => state.update(action),
        }
        false
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, catalog: Option<&Catalog>) {
        match self {
            Self::Result(state) => state.render(frame, area, catalog),
            Self::Menu(menu) => menu.render(frame, area),
            Self::Form(form) => form.render(frame, area),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_requires_confirmation() {
        let mut app = App::init();
        let mut page = Page::menu();

        for _ in 0..4 {
            assert!(!page.update(Action::Down, &mut app));
        }

        assert!(!page.update(Action::Accept, &mut app));
        assert!(matches!(page, Page::Form(_)));
        assert!(!page.update(Action::Up, &mut app));
        assert!(!page.update(Action::Accept, &mut app));
        assert!(!page.update(Action::Character(' '), &mut app));
        assert!(page.update(Action::Accept, &mut app));
    }
}
