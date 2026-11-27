use super::{
    super::input::Action,
    form::{FormKind, FormPage},
};
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    widgets::{List, ListState},
};

pub struct MenuPageState {
    list: ListState,
}

impl MenuPageState {
    pub fn new() -> Self {
        Self {
            list: ListState::default().with_selected(Some(0)),
        }
    }

    /// Handles navigation and opens the form selected with Enter.
    pub fn update(&mut self, action: Action) -> Option<FormPage> {
        match action {
            Action::Up => self.list.select_previous(),
            Action::Down => self.list.select_next(),
            Action::Accept => {
                return FormKind::options()
                    .get(self.list.selected()?)
                    .copied()
                    .map(FormPage::new);
            }
            _ => {}
        }
        None
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect) {
        let list =
            List::new(FormKind::options().map(FormKind::title)).highlight_style(Style::new().reversed());
        frame.render_stateful_widget(list, area, &mut self.list);
    }
}
