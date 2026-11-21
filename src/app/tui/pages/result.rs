use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Block, Borders, Cell, Row, Table, Tabs};

use crate::files::catalog::Catalog;
use crate::files::imagefile::ImageFile;
use crate::files::media::Media;
use crate::files::musicfile::{Music, MusicFile};
use crate::files::videofile::VideoFile;

// ---------------- tabs ---------------------

/// Selects which media table appears on the results page
#[derive(Clone, Copy)]
pub enum ResultTab {
    /// Shows the tracks in the current catalog
    Music,
    /// Shows the image table for the result
    Images,
    /// Shows the video table for the result
    Videos,
}

impl ResultTab {
    /// Moves one tab to the left, wrapping from Music to Videos.
    pub fn previous(self) -> Self {
        match self {
            Self::Music => Self::Videos,
            Self::Images => Self::Music,
            Self::Videos => Self::Images,
        }
    }

    /// Moves one tab to the right, wrapping from Videos to Music.
    pub fn next(self) -> Self {
        match self {
            Self::Music => Self::Images,
            Self::Images => Self::Videos,
            Self::Videos => Self::Music,
        }
    }
}

/// Draws the tab bar and highlights the active tab
fn render_tabs(frame: &mut Frame, area: Rect, tab: ResultTab) {

    let selected = match tab {
        ResultTab::Music => 0,
        ResultTab::Images => 1,
        ResultTab::Videos => 2,
    };

    let tabs = Tabs::new(["Music", "Images", "Videos"])
        .select(selected)
        .highlight_style(Style::new().reversed());

    frame.render_widget(tabs, area);
}

// ---------------- result page ---------------------

/// Draws the tabs and the table for the selected media type
pub fn render(
    frame: &mut Frame, 
    area: Rect, catalog: 
    Option<&Catalog>, 
    tab: ResultTab
){

    let [tabs_area, separator_area, table_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(area);

    render_tabs(frame, tabs_area, tab);
    frame.render_widget(Block::new().borders(Borders::TOP), separator_area);

    let table = match tab {
        ResultTab::Music => music_table(catalog),
        ResultTab::Images => image_table(catalog),
        ResultTab::Videos => video_table(catalog),
    };
    frame.render_widget(table, table_area);
}

// ---------------- music ---------------------

/// Builds the music table from the catalog
fn music_table(catalog: Option<&Catalog>) -> Table {
    
    let tracks = match catalog {
        Some(catalog) => catalog.music.as_slice(),
        None => &[],
    };
    let rows = tracks.iter().map(music_file_to_row);
    let header = Row::new(["artist", "title", "album", "dur"]);
    let widths = [
        Constraint::Fill(2),
        Constraint::Fill(3),
        Constraint::Fill(2),
        Constraint::Length(8),
    ];

    Table::new(rows, widths).header(header)
}

/// Builds a track row from a MusicFile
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

// ---------------- images ---------------------

/// Builds the image table
fn image_table(catalog: Option<&Catalog>) -> Table {
    let images = match catalog {
        Some(catalog) => catalog.images.as_slice(),
        None => &[],
    };
    let rows = images.iter().map(image_file_to_row);
    let header = Row::new(["file", "dim"]);
    let widths = [
        Constraint::Fill(1), 
        Constraint::Length(8)
    ];

    Table::new(rows, widths).header(header)
}

/// Builds an image row from an image file
fn image_file_to_row(file: &ImageFile) -> Row {
    let name = String::from("NA");
    let dimensions = String::from("NA");

    Row::new([
        Cell::from(name), 
        Cell::from(dimensions),
    ])
}

// ---------------- videos ---------------------

/// Builds the video table
fn video_table(catalog: Option<&Catalog>) -> Table {
    let videos = match catalog {
        Some(catalog) => catalog.videos.as_slice(),
        None => &[],
    };
    let rows = videos.iter().map(video_file_to_row);
    let header = Row::new(["file", "res", "dur"]);
    let widths = [
        Constraint::Fill(1),
        Constraint::Length(8),
        Constraint::Length(8),
    ];

    Table::new(rows, widths).header(header)
}

/// Builds a video row from a video file
fn video_file_to_row(file: &VideoFile) -> Row {
    let name = String::from("NA");
    let resolution = String::from("NA");
    let duration = String::from("NA");

    Row::new([
        Cell::from(name), 
        Cell::from(resolution), 
        Cell::from(duration),
    ])
}
