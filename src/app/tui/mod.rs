mod input;
use self::input::Action;

use color_eyre::Result;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Block, BorderType, Cell, Padding, Row, Table};
use ratatui::{DefaultTerminal, Frame};

use super::{App, Commands};
use crate::files::catalog::Catalog;
use crate::files::musicfile::{Music, MusicFile};

enum Page {
    Result,
}

struct TuiState<'cat> {
    page: Page,
    catalog: Option<&'cat Catalog>,
}

impl<'cat> TuiState<'cat> {
    fn new(catalog: Option<&'cat Catalog>) -> Self {
        Self {
            page: Page::Result,
            catalog,
        }
    }
}

/// The entry point for the interactive interface
/// Implementation seen on : https://www.youtube.com/watch?v=ZTbxXpyqpQ0
pub fn run(app: &mut App) -> Result<()> {
    let _ = app.exec(Commands::Scan { path: None }); // Temporary scan for testing.

    let state = TuiState::new(app.catalog());

    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = handle_logic(terminal, &state);

    ratatui::restore();

    result
}

/// Manages the cycling through the Pages
fn handle_logic(mut terminal: DefaultTerminal, state: &TuiState<'_>) -> Result<()> {
    loop {
        terminal.draw(|frame| render(frame, state))?; // anonymous function adapting render() to draw()
        match input::read()? {
            Action::Back => break,
            _ => (),
        }
    }
    Ok(())
}

/// Manages the render top level frame for the tui
/// Chooses the correct page to render on the terminal
fn render(frame: &mut Frame, state: &TuiState) {

    let area = frame.area();

    let items = match state.catalog {
        Some(cat) => cat.music.len(),
        None => 0
    };

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Medman ")
        .title_bottom(format!(" {items} items in current catalog "))
        .padding(Padding::horizontal(1));

    let content_area = block.inner(area);
    frame.render_widget(block, area);

    match state.page {
        Page::Result => render_result_page(frame, content_area, state.catalog),
    }
}

/// Turns a Table of songs into a Page to display
/// Implementation seen on: https://ratatui.rs/examples/widgets/table/
fn render_result_page(frame: &mut Frame, area: Rect, catalog: Option<&Catalog>) {
    let tracks = catalog.map_or(&[][..], |catalog| catalog.music.as_slice());
    let rows = tracks.iter().map(music_file_to_row).collect();
    frame.render_widget(rows_to_table(rows), area);
}

/// Turns a list of Rows representing songs into a Table to display
fn rows_to_table(rows: Vec<Row>) -> Table {
    let header = Row::new(["Artist", "Title", "Album", "Duration"]);

    let widths = [
        Constraint::Fill(2),
        Constraint::Fill(3),
        Constraint::Fill(2),
        Constraint::Length(8),
    ];

    Table::new(rows, widths).header(header)
}

/// Turns a MusicFile coming from the catalog into a Row to display
fn music_file_to_row(track: &MusicFile) -> Row {
    let artist = track.artist().unwrap_or("NA");
    let title = track.title().unwrap_or("NA");
    let album = track.album().unwrap_or("NA");

    let duration = match track.duration() {
        Some(duration) => {
            let seconds = duration.as_secs();
            format!("{}:{:02}", seconds / 60, seconds % 60)
        }
        None => String::from("NA"),
    };

    Row::new([
        Cell::from(artist),
        Cell::from(title),
        Cell::from(album),
        Cell::from(duration),
    ])
}
