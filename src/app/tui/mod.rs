mod input;
mod pages;

use color_eyre::Result;
use ratatui::{
    widgets::{Block, BorderType, Padding},
    DefaultTerminal, 
    Frame,
};

use self::{input::Action, pages::Page};
use super::App;
use crate::files::catalog::Catalog;

// ---------------- tui logic ---------------------

/// The entry point for the interactive interface
/// Implementation seen on : https://www.youtube.com/watch?v=ZTbxXpyqpQ0
pub fn run(app: &mut App) -> Result<()> {
    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = run_loop(terminal, app, Page::menu());

    ratatui::restore();

    result
}

/// Redraws the active page after each action until the user exits.
fn run_loop(mut terminal: DefaultTerminal, app: &mut App, mut page: Page) -> Result<()> {
    loop {
        terminal.draw(|frame| render(frame, app.catalog(), &mut page))?;
        match input::read()? {
            Action::Back if page.back() => return Ok(()),
            action => page.update(action, app),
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
