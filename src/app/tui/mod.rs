mod input;
mod pages;

use self::{input::Action, pages::Page};

use color_eyre::Result;
use ratatui::widgets::{Block, BorderType, Padding};
use ratatui::{DefaultTerminal, Frame};

use super::{App, Commands};
use crate::files::catalog::Catalog;

// ---------------- tui logic ---------------------

/// The entry point for the interactive interface
/// Implementation seen on : https://www.youtube.com/watch?v=ZTbxXpyqpQ0
pub fn run(app: &mut App) -> Result<()> {
    let _ = app.exec(Commands::Scan { path: None }); // Temporary scan for testing.

    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = run_loop(terminal, app, Page::results());

    ratatui::restore();

    result
}

/// Redraws the active page after each action until the user exits.
fn run_loop(mut terminal: DefaultTerminal, app: &App, mut page: Page) -> Result<()> {
    loop {
        terminal.draw(|frame| render(frame, app.catalog(), &mut page))?;
        match input::read()? {
            Action::Back => return Ok(()),
            action => page.update(action),
        }
    }
}

// ---------------- rendering ---------------------

/// Draws the shared frame around the active page.
fn render(frame: &mut Frame, catalog: Option<&Catalog>, page: &mut Page) {
    let area = frame.area();

    let (musics, images, videos) = match catalog {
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
        .title_bottom(format!(
            " [{musics} musics] [{images} images] [{videos} videos] "
        ))
        .padding(Padding::horizontal(1));

    let content_area = block.inner(area);
    frame.render_widget(block, area);

    page.render(frame, content_area, catalog);
}
