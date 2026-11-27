use super::Action;
use crate::export::ExportFormat;
use ratatui::{
    style::Style,
    text::Line,
    widgets::{Block, BorderType, Paragraph},
};

/// Borrows the form value edited by one field.
pub enum Field<'a> {
    Text(&'static str, &'a mut String, &'static str),
    Format(&'a mut ExportFormat),
    Checkbox(&'static str, &'a mut bool),
}

impl Field<'_> {
    pub fn update(&mut self, action: Action) {
        match self {
            Self::Text(_, value, _) => update_text(value, action),
            Self::Format(format) => update_format(format, action),
            Self::Checkbox(_, checked) => update_checkbox(checked, action),
        }
    }

    pub fn render(&self, active: bool) -> Paragraph<'_> {
        let border_style = if active {
            Style::new()
        } else {
            Style::new().dim()
        };
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(border_style)
            .title(format!(" {} ", self.title()));

        Paragraph::new(self.content()).block(block)
    }

    fn title(&self) -> &'static str {
        match self {
            Self::Text(title, ..) | Self::Checkbox(title, _) => title,
            Self::Format(_) => "Format",
        }
    }

    fn content(&self) -> Line<'_> {
        match self {
            Self::Text(_, value, default) if value.is_empty() => Line::raw(*default),
            Self::Text(_, value, _) => Line::raw(value.as_str()),
            Self::Format(format) => Line::raw(format!("< {} >", format_name(format))),
            Self::Checkbox(_, checked) => Line::raw(if **checked { "[x] Yes" } else { "[ ] No" }),
        }
    }
}

// --------------- text field -------------------

fn update_text(value: &mut String, action: Action) {
    match action {
        Action::Character(c) => value.push(c),
        Action::Backspace => {
            value.pop();
        }
        _ => {}
    }
}

// --------------- checkbox -------------------

fn update_checkbox(checked: &mut bool, action: Action) {
    if matches!(
        action,
        Action::Left | Action::Right | Action::Character(' ')
    ) {
        *checked = !*checked;
    }
}

// --------------- file format -------------------

fn update_format(format: &mut ExportFormat, action: Action) {
    match action {
        Action::Right => *format = next_format(*format),
        Action::Left => *format = previous_format(*format),
        _ => {}
    }
}

fn format_name(format: &ExportFormat) -> &'static str {
    match format {
        ExportFormat::Json => "JSON",
        ExportFormat::Markdown => "Markdown",
        ExportFormat::M3u => "M3U",
        ExportFormat::Csv => "CSV",
    }
}

fn next_format(format: ExportFormat) -> ExportFormat {
    match format {
        ExportFormat::Json => ExportFormat::Markdown,
        ExportFormat::Markdown => ExportFormat::M3u,
        ExportFormat::M3u => ExportFormat::Csv,
        ExportFormat::Csv => ExportFormat::Json,
    }
}

fn previous_format(format: ExportFormat) -> ExportFormat {
    match format {
        ExportFormat::Json => ExportFormat::Csv,
        ExportFormat::Csv => ExportFormat::M3u,
        ExportFormat::M3u => ExportFormat::Markdown,
        ExportFormat::Markdown => ExportFormat::Json,
    }
}
