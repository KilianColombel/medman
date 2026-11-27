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
    pub fn render(&self, active: bool) -> Paragraph<'_> {
        let (title, value) = match self {
            Self::Text(title, value, default) => {
                let text = if value.is_empty() {
                    *default
                } else {
                    value.as_str()
                };
                (*title, Line::raw(text))
            }
            Self::Format(format) => {
                let name = match format {
                    ExportFormat::Json => "JSON",
                    ExportFormat::Markdown => "Markdown",
                    ExportFormat::M3u => "M3U",
                    ExportFormat::Csv => "CSV",
                };
                ("Format", Line::raw(format!("< {name} >")))
            }
            Self::Checkbox(title, value) => (
                *title,
                Line::raw(if **value { "[x] Yes" } else { "[ ] No" }),
            ),
        };
        let border_style = if active {
            Style::new()
        } else {
            Style::new().dim()
        };
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(border_style)
            .title(format!(" {title} "));

        Paragraph::new(value).block(block)
    }

    pub fn update(&mut self, action: Action) {
        use ExportFormat::{Csv, Json, M3u, Markdown};
        match (self, action) {
            (Self::Text(_, value, _), Action::Character(c)) => value.push(c),
            (Self::Text(_, value, _), Action::Backspace) => {
                value.pop();
            }
            (Self::Checkbox(_, value), Action::Left | Action::Right | Action::Character(' ')) => {
                **value = !**value
            }
            (Self::Format(format), Action::Right) => {
                **format = match **format {
                    Json => Markdown,
                    Markdown => M3u,
                    M3u => Csv,
                    Csv => Json,
                }
            }
            (Self::Format(format), Action::Left) => {
                **format = match **format {
                    Json => Csv,
                    Csv => M3u,
                    M3u => Markdown,
                    Markdown => Json,
                }
            }
            _ => {}
        }
    }
}
