use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::{Block, Borders, Cell, Row, Table, TableState, Tabs},
};

use crate::files::{
    catalog::Catalog,
    imagefile::ImageFile,
    media::duration_to_string,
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

/// Stores the active tab and the state of each media table
pub struct ResultPageState {
    tab: ResultTab,
    music: TableState,
    images: TableState,
    videos: TableState,
}

impl ResultPageState {
    /// Opens the Music tab and selects the first row of each nonempty table
    pub fn new(catalog: Option<&Catalog>) -> Self {
        let (music, images, videos) = match catalog {
            Some(catalog) => (
                (!catalog.music.is_empty()).then_some(0),
                (!catalog.images.is_empty()).then_some(0),
                (!catalog.videos.is_empty()).then_some(0),
            ),
            None => (None, None, None),
        };

        Self {
            tab: ResultTab::Music,
            music: TableState::default().with_selected(music),
            images: TableState::default().with_selected(images),
            videos: TableState::default().with_selected(videos),
        }
    }

    /// Activates the tab to the left, wrapping around at the start
    pub fn previous_tab(&mut self) {
        self.tab = self.tab.previous();
    }

    /// Activates the tab to the right, wrapping around at the end
    pub fn next_tab(&mut self) {
        self.tab = self.tab.next();
    }

    /// Moves the selected row within the active table
    pub fn move_selection(&mut self, catalog: Option<&Catalog>, step: isize) {
        let Some(catalog) = catalog else {
            return;
        };
        let (table_state, row_count) = match self.tab {
            ResultTab::Music => (&mut self.music, catalog.music.len()),
            ResultTab::Images => (&mut self.images, catalog.images.len()),
            ResultTab::Videos => (&mut self.videos, catalog.videos.len()),
        };

        if let (Some(selected), Some(last_row)) = (table_state.selected(), row_count.checked_sub(1))
        {
            let next = selected.saturating_add_signed(step).min(last_row);
            table_state.select(Some(next));
        }
    }
}

/// Draws the tabs and the table for the selected media type
pub fn render(
    frame: &mut Frame,
    area: Rect,
    catalog: Option<&Catalog>,
    state: &mut ResultPageState,
) {
    let [tabs_area, separator_area, table_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(area);

    render_tabs(frame, tabs_area, state.tab);
    frame.render_widget(Block::new().borders(Borders::TOP), separator_area);

    let (table, table_state) = match state.tab {
        ResultTab::Music => (music_table(catalog), &mut state.music),
        ResultTab::Images => (image_table(catalog), &mut state.images),
        ResultTab::Videos => (video_table(catalog), &mut state.videos),
    };

    frame.render_stateful_widget(
        table.row_highlight_style(Style::new().reversed()),
        table_area,
        table_state,
    );

    // Draw the separator in the space reserved below the header.
    if let Some(header_separator) = table_area.rows().nth(1) {
        frame.render_widget(Block::new().borders(Borders::TOP), header_separator);
    }
}

/// Builds a header with one line reserved for the separator
fn table_header(labels: impl IntoIterator<Item = &'static str>) -> Row<'static> {
    Row::new(labels).bottom_margin(1)
}

// ---------------- music table ---------------------

/// Builds the music table from the catalog
fn music_table(catalog: Option<&Catalog>) -> Table {
    let tracks = match catalog {
        Some(catalog) => catalog.music.as_slice(),
        None => &[],
    };
    let rows = tracks.iter().map(music_file_to_row);
    let header = table_header(["artist", "title", "album", "dur"]);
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

    let duration = duration_to_string(track.duration());

    Row::new([
        Cell::from(artist),
        Cell::from(title),
        Cell::from(album),
        Cell::from(duration),
    ])
}

// ---------------- images table ---------------------

/// Builds the image table
fn image_table(catalog: Option<&Catalog>) -> Table {
    let images = match catalog {
        Some(catalog) => catalog.images.as_slice(),
        None => &[],
    };
    let rows = images.iter().map(image_file_to_row);
    let header = table_header(["file", "dim"]);
    let widths = [Constraint::Fill(1), Constraint::Length(8)];

    Table::new(rows, widths).header(header)
}

/// Builds an image row from an image file
fn image_file_to_row(file: &ImageFile) -> Row {
    let name = String::from("NA");
    let dimensions = String::from("NA");

    Row::new([Cell::from(name), Cell::from(dimensions)])
}

// ---------------- videos table ---------------------

/// Builds the video table
fn video_table(catalog: Option<&Catalog>) -> Table {
    let videos = match catalog {
        Some(catalog) => catalog.videos.as_slice(),
        None => &[],
    };
    let rows = videos.iter().map(video_file_to_row);
    let header = table_header(["file", "res", "dur"]);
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

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend, style::Modifier};
    use std::path::Path;

    #[test]
    fn draws_header_separator_and_highlights_selected_file() {
        let catalog = Catalog {
            images: vec![ImageFile::new(Path::new("image.png")); 2],
            ..Catalog::default()
        };
        let mut state = ResultPageState::new(Some(&catalog));
        state.next_tab();
        state.move_selection(Some(&catalog), 1);

        let mut terminal = Terminal::new(TestBackend::new(40, 8)).unwrap();
        let frame = terminal
            .draw(|frame| render(frame, frame.area(), Some(&catalog), &mut state))
            .unwrap();

        assert_eq!(frame.buffer[(0, 3)].symbol(), "─");
        assert!(frame.buffer[(0, 5)].modifier.contains(Modifier::REVERSED));
    }
}
