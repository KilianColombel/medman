mod input;
mod pages;

use self::input::Action;
use self::pages::result::{self, ResultTab};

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
    result_tab: ResultTab,
}

impl<'cat> TuiState<'cat> {
    fn new(catalog: Option<&'cat Catalog>) -> Self {
        Self {
            page: Page::Result,
            catalog,
            result_tab: ResultTab::Music,
        }
    }
}

/// The entry point for the interactive interface
/// Implementation seen on : https://www.youtube.com/watch?v=ZTbxXpyqpQ0
pub fn run(app: &mut App) -> Result<()> {
    let _ = app.exec(Commands::Scan { path: None }); // Temporary scan for testing.

    let mut state = TuiState::new(app.catalog());

    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = tui_engine(terminal, &mut state);

    ratatui::restore();

    result
}

/// Manages the cycling through the Pages
fn tui_engine(mut terminal: DefaultTerminal, state: &mut TuiState) -> Result<()> {
    loop {
        terminal.draw(|frame| render(frame, state))?; // anonymous function adapting render() to draw()
        match input::read()? {
            Action::Back => break,
            Action::Left => state.result_tab = state.result_tab.previous(),
            Action::Right => state.result_tab = state.result_tab.next(),
            _ => (),
        }
    }
    Ok(())
}

/// Manages the render top level frame for the tui
/// Chooses the correct page to render on the terminal
fn render(frame: &mut Frame, state: &TuiState) {

    let area = frame.area();

    let (musics, images, videos) = match state.catalog {
        Some(catalog) => (catalog.music.len(), catalog.images.len(), catalog.videos.len()),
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
        Page::Result => result::render(frame, content_area, state.catalog, state.result_tab),
    }
}
