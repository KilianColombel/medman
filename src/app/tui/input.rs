use crate::error::AppError;

use ratatui::crossterm::event::{
    self, Event, KeyCode, KeyEventKind
};


pub enum Action {
    Quit,
    Accept,
    Up,
    Down,
    Backspace,
    Character(char),
    Continue,
}

/// Returns the Action given by the user
pub fn read() -> Result<Action, AppError> {
    let action = match event::read()? {
        Event::Key(key) if key.kind == KeyEventKind::Press => {
            match key.code {
                KeyCode::Enter => Action::Accept,
                KeyCode::Esc => Action::Quit,
                KeyCode::Up => Action::Up,
                KeyCode::Down => Action::Down,
                KeyCode::Backspace => Action::Backspace,
                KeyCode::Char(character) => Action::Character(character),

                _ => Action::Continue,
            }
        }

        _ => Action::Continue,
    };

    Ok(action)
}
