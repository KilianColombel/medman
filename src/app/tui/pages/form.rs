use ratatui::{Frame, layout::Rect, widgets::Paragraph};

use super::super::input::Action;

pub enum FormPageState {
    ScanFormState // elements: Vec<Box<dyn FormElement>>,
}

impl FormPageState {
    /// Returns whether the active form was submitted
    pub fn update(&self, action: Action) -> bool {
        action == Action::Accept
    }

    /// Draws the form for the selected command
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let form = Paragraph::new("Enter to scan...");

        frame.render_widget(form, area);
    }

    fn next() {

    }

    fn previous() {

    }
}
