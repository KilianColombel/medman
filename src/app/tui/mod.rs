use std::process::ExitCode;

mod input;
use self::input::Action;

use ratatui::{DefaultTerminal, Frame, layout::{Constraint, Layout}, widgets::{Block, BorderType, Cell, Padding, Paragraph, Row, Widget}};
use color_eyre::eyre::{Ok, Result};
use crate::files::{catalog::{self, Catalog}, musicfile::{Music, MusicFile}};

use super::App;

struct TuiState<'cat> {
    catalog: Option<&'cat Catalog> // forced to use lifetimes, else validation error
}

impl<'cat> TuiState<'cat> {
    fn new(catalog: Option<&'cat Catalog>) -> Self {
        Self {
            catalog
        }
    }
}

/// The entry point for the interactive interface
/// Implementation seen on : https://www.youtube.com/watch?v=ZTbxXpyqpQ0
pub fn run(app: &mut App) -> Result<()> {
    let mut state = TuiState::new(app.catalog());

    color_eyre::install()?;

    let mut terminal = ratatui::init();
    let result = handle_logic(terminal, &mut state);

    ratatui::restore();
    
    result
}


fn handle_logic(mut terminal: DefaultTerminal, state: &mut TuiState) -> Result<()> {
    loop {
        terminal.draw(|frame| handle_render(frame, state))?; // anonymous function adapting handle_render to draw()
        match input::read()? {
            Action::Back => break,
            _ => ()
        }
    }
    Ok(())
}

/// 
/// Implementation seen on: https://ratatui.rs/examples/widgets/table/
fn handle_render(frame: &mut Frame, state: &TuiState) {
    let [border] = Layout::vertical([Constraint::Fill(1)])
        .margin(0)
        .areas(frame.area());

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Medman ")
        .padding(Padding::horizontal(1));

    let paragraph = Paragraph::new("Hello world!").block(block);

    frame.render_widget(paragraph, border);
}
