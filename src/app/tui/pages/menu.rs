use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    widgets::{List, ListState},
};

use super::{
    form::FormPageState,
    super::input::Action,
};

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

    /// Handles navigation and returns the form selected with Enter
    pub fn update(&mut self, action: Action) -> Option<FormPageState> {
        match action {
            Action::Up => self.list.select_previous(),
            Action::Down => self.list.select_next(),
            Action::Accept => return self.accept(),
            _ => (),
        }

        None
    }

    fn accept(&self) -> Option<FormPageState> {
        let selected = self.list.selected()?;
        match *self.commands.get(selected)? {
            "Scan" => Some(FormPageState::ScanFormState),
            _ => None,
        }
    }

    /// Draws the command list and highlights the active command
    pub fn render(&mut self, frame: &mut Frame, area: Rect) {
        let list = List::new(self.commands).highlight_style(Style::new().reversed());

        frame.render_stateful_widget(list, area, &mut self.list);
    }
}
