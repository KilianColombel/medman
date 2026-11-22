use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    widgets::{List, ListState},
};

use crate::app::tui::input::Action;

pub struct MenuPageState {
    list: ListState,
    commands: [&'static str; 7],
}

impl MenuPageState {
    pub fn new() -> Self {
        Self {
            list: ListState::default().with_selected(Some(0)),
            commands: ["Scan", "Search", "Save", "Load", "Write", "Tag", "Scrap"],
        }
    }

    /// Handles command navigation on the menu page
    pub fn update(&mut self, action: Action) {
        match action {
            Action::Up => self.list.select_previous(),
            Action::Down => self.list.select_next(),
            Action::Accept => () /* TODO: implement forms */,
            _ => (),
        }
    }

    /// Draws the command list and highlights the active command
    pub fn render(&mut self, frame: &mut Frame, area: Rect) {
        let list = List::new(self.commands).highlight_style(Style::new().reversed());

        frame.render_stateful_widget(list, area, &mut self.list);
    }
}
