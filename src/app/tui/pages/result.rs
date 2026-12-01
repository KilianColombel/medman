use std::collections::BTreeSet;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::{Block, Borders, Cell, Row, Table, TableState, Tabs},
};

use super::super::input::Action;
use crate::files::{
    catalog::Catalog,
    imagefile::{Image, ImageFile},
    media::{Media, duration_to_string},
    musicfile::{Music, MusicFile},
    videofile::VideoFile,
};

// ---------------- tabs ---------------------

/// Selects which media table appears on the results page
#[derive(Clone, Copy)]
enum ResultTab {
    /// Shows the tracks in the current catalog
    Music,
    /// Shows the image table for the result
    Images,
    /// Shows the video table for the result
    Videos,
}

impl ResultTab {
    /// Returns the previous tab
    fn previous(self) -> Self {
        match self {
            Self::Music => Self::Videos,
            Self::Images => Self::Music,
            Self::Videos => Self::Images,
        }
    }

    /// Returns the next tab
    fn next(self) -> Self {
        match self {
            Self::Music => Self::Images,
            Self::Images => Self::Videos,
            Self::Videos => Self::Music,
        }
    }

    /// Draws the tab bar and highlights this tab.
    fn render(self, frame: &mut Frame, area: Rect) {
        let selected = match self {
            Self::Music => 0,
            Self::Images => 1,
            Self::Videos => 2,
        };

        let tabs = Tabs::new(["Music", "Images", "Videos"])
            .select(selected)
            .highlight_style(Style::new().reversed());

        frame.render_widget(tabs, area);
    }
}

// ---------------- result page ---------------------

/// ResultPageState tracks the active tab and each table's selection and scroll
/// position across frames using `ResultTab` and Ratatui's `TableState`.
///
/// Between draws, `update` handles navigation. On each draw, Ratatui uses the
/// active table's state to highlight the selected row and keep it in view.
pub struct ResultPageState {
    tab: ResultTab,
    music: TableState,
    images: TableState,
    videos: TableState,
}

impl ResultPageState {
    /// Opens the Music tab and selects the first row of each table
    pub fn new() -> Self {
        Self {
            tab: ResultTab::Music,
            music: TableState::default().with_selected(0),
            images: TableState::default().with_selected(0),
            videos: TableState::default().with_selected(0),
        }
    }

    /// Handles tab and row navigation on the results page
    pub fn update(&mut self, action: Action) {
        match action {
            Action::Left => self.tab = self.tab.previous(),
            Action::Right => self.tab = self.tab.next(),
            Action::Up => self.active_table_state().select_previous(),
            Action::Down => self.active_table_state().select_next(),
            _ => (),
        }
    }

    fn active_table_state(&mut self) -> &mut TableState {
        match self.tab {
            ResultTab::Music => &mut self.music,
            ResultTab::Images => &mut self.images,
            ResultTab::Videos => &mut self.videos,
        }
    }

    /// Draws the tabs and the table for the selected media type
    pub fn render(&mut self, frame: &mut Frame, area: Rect, catalog: Option<&Catalog>) {
        let [tabs_area, separator_area, table_area] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(area);

        self.tab.render(frame, tabs_area);
        frame.render_widget(Block::new().borders(Borders::TOP), separator_area);

        let table = match self.tab {
            ResultTab::Music => music_table(catalog),
            ResultTab::Images => image_table(catalog),
            ResultTab::Videos => video_table(catalog),
        };

        frame.render_stateful_widget(
            table.row_highlight_style(Style::new().reversed()),
            table_area,
            self.active_table_state(),
        );

        if let Some(header_separator) = table_area.rows().nth(1) {
            frame.render_widget(Block::new().borders(Borders::TOP), header_separator);
        }
    }
}

// ---------------- music table ---------------------

/// Builds the music table from the catalog
fn music_table<'cat>(catalog: Option<&'cat Catalog>) -> Table<'cat> {
    let tracks = match catalog {
        Some(catalog) => catalog.music.as_slice(),
        None => &[],
    };
    let rows = tracks.iter().map(music_file_to_row);
    let header = Row::new(["artist", "title", "album", "tags", "dur", "year"]).bottom_margin(1);
    let widths = [
        Constraint::Fill(3),
        Constraint::Fill(3),
        Constraint::Fill(3),
        Constraint::Fill(2),
        Constraint::Fill(1),
        Constraint::Fill(1),
    ];

    Table::new(rows, widths).header(header)
}

/// Builds a track row from a MusicFile
fn music_file_to_row<'m>(track: &'m MusicFile) -> Row<'m> {
    let artist = track.artist().unwrap_or("NA");
    let title = track.title().unwrap_or("NA");
    let album = track.album().unwrap_or("NA");

    let duration = duration_to_string(track.duration());
    let year = track
        .year()
        .map_or_else(|| String::from("NA"), |year| year.to_string());

    Row::new([
        Cell::from(artist),
        Cell::from(title),
        Cell::from(album),
        Cell::from(tags_to_string(track.tags())),
        Cell::from(duration),
        Cell::from(year),
    ])
}

// ---------------- images table ---------------------

/// Builds the image table
fn image_table<'c>(catalog: Option<&'c Catalog>) -> Table<'c> {
    let images = match catalog {
        Some(catalog) => catalog.images.as_slice(),
        None => &[],
    };
    let rows = images.iter().map(image_file_to_row);
    let header = Row::new(["file", "modified", "location", "tags", "dim"]).bottom_margin(1);
    let widths = [
        Constraint::Fill(2),
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
    ];

    Table::new(rows, widths).header(header)
}

/// Builds an image row from an image file
fn image_file_to_row<'f>(file: &'f ImageFile) -> Row<'f> {
    let name = file
        .path()
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();
    let dimensions = dimensions_to_string(file.dimensions());
    let modified = file
        .modified_at()
        .map_or_else(|| String::from("NA"), |date| date.format("%Y-%m-%d").to_string());
    let location = file.location.as_deref().unwrap_or("NA");
    let tags = tags_to_string(file.tags());

    Row::new([
        Cell::from(name),
        Cell::from(modified),
        Cell::from(location),
        Cell::from(tags),
        Cell::from(dimensions),
    ])
}

// ---------------- videos table ---------------------

/// Builds the video table
fn video_table<'c>(catalog: Option<&'c Catalog>) -> Table<'c> {
    let videos = match catalog {
        Some(catalog) => catalog.videos.as_slice(),
        None => &[],
    };
    let rows = videos.iter().map(video_file_to_row);
    let header = Row::new(["file", "res", "dur"]).bottom_margin(1);
    let widths = [
        Constraint::Fill(1),
        Constraint::Length(8),
        Constraint::Length(8),
    ];

    Table::new(rows, widths).header(header)
}

/// Builds a video row from a video file
fn video_file_to_row<'v>(file: &'v VideoFile) -> Row<'v> {
    let name = file.path().file_name().unwrap().to_string_lossy();
    let resolution = dimensions_to_string(file.resolution);
    let duration = duration_to_string(file.duration);

    Row::new([
        Cell::from(name),
        Cell::from(resolution),
        Cell::from(duration),
    ])
}

fn dimensions_to_string(size: Option<(u32, u32)>) -> String {
    match size {
        Some((width, height)) => format!("{width}x{height}"),
        None => String::from("NA"),
    }
}

fn tags_to_string(tags: Option<&BTreeSet<String>>) -> String {
    let Some(tags) = tags else {
        return String::from("NA");
    };
    if tags.is_empty() {
        return String::from("NA");
    }
    tags.iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("; ")
}
