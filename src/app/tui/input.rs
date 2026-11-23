use crate::error::AppError;

use ratatui::crossterm::event::{ self, Event, KeyCode, KeyEventKind };

#[derive(PartialEq)]
pub enum Action {
    Back,
    Accept,
    Up,
    Down,
    Left,
    Right,
    Backspace,
    Character(char),
    Continue,
}

/// Returns the Action given by the user
/// seen on : https://ratatui.rs/examples/apps/user_input/
pub fn read() -> Result<Action, AppError> {
    let action = match event::read()? {
        Event::Key(key) if key.kind == KeyEventKind::Press => {
            match key.code {
                KeyCode::Enter => Action::Accept,
                KeyCode::Esc => Action::Back,
                KeyCode::Up => Action::Up,
                KeyCode::Left => Action::Left,
                KeyCode::Right => Action::Right,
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
