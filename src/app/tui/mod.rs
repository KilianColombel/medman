mod input;
mod pages;

use self::input::Action;
use self::pages::result::{self, ResultPageState};

use color_eyre::Result;
use ratatui::widgets::{Block, BorderType, Padding};
use ratatui::{DefaultTerminal, Frame};

use super::{App, Commands};
use crate::files::catalog::Catalog;

enum Page {
    Result,
}

struct TuiState<'cat> {
    page: Page,
    catalog: Option<&'cat Catalog>,
    result: ResultPageState,
}

impl<'cat> TuiState<'cat> {
    fn new(catalog: Option<&'cat Catalog>) -> Self {
        Self {
            page: Page::Result,
            catalog,
            result: ResultPageState::new(catalog),
        }
    }
}

// ---------------- tui logic ---------------------

/// The entry point for the interactive interface
/// Implementation seen on : https://www.youtube.com/watch?v=ZTbxXpyqpQ0
pub fn run(app: &mut App) -> Result<()> {
    let _ = app.exec(Commands::Scan { path: None }); // Temporary scan for testing.

    let mut state = TuiState::new(app.catalog());

    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = state_manager(terminal, &mut state);

    ratatui::restore();

    result
}

/// Manages the cycling through the Pages
fn state_manager(mut terminal: DefaultTerminal, state: &mut TuiState) -> Result<()> {
    loop {
        terminal.draw(|frame| render(frame, state))?; // anonymous function adapting render() to draw() with current state
        match input::read()? {
            Action::Back => break,
            Action::Left => state.result.previous_tab(),
            Action::Right => state.result.next_tab(),
            Action::Up => state.result.move_selection(state.catalog, -1),
            Action::Down => state.result.move_selection(state.catalog, 1),
            _ => (),
        }
    }
    Ok(())
}

// ---------------- rendering ---------------------

/// Manages the render top level frame for the tui
/// Chooses the correct page to render on the terminal
fn render(frame: &mut Frame, state: &mut TuiState) {
    let area = frame.area();

    let (musics, images, videos) = match state.catalog {
        Some(catalog) => (
            catalog.music.len(),
            catalog.images.len(),
            catalog.videos.len(),
        ),
        None => (0, 0, 0),
    };

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Medman ")
        .title_bottom(format!(" [{musics} musics] [{images} images] [{videos} videos] "))
        .padding(Padding::horizontal(1));

    let content_area = block.inner(area);
    frame.render_widget(block, area);

    match state.page {
        Page::Result => result::render(frame, content_area, state.catalog, &mut state.result),
    }
}
