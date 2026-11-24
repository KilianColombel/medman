use ratatui::{
    style::Style,
    text::{Line, Span},
    widgets::ListItem,
};

use super::Action;

pub enum FormElem {
    TextField {
        title: String,
        default: String,
        description: String,
        value: String,
    },
    EnumChoiceField {
        title: String,
        choices: Vec<String>,
        description: String,
        selected: usize,
    },
    BooleanChoiceField {
        title: String,
        description: String,
        checked: bool,
    },
}

pub enum FormValue<'a> {
    Text(&'a str),
    Choice(&'a str),
    Boolean(bool),
}

impl FormElem {
    pub fn text(title: &str, default: &str, description: &str) -> Self {
        Self::TextField {
            title: title.into(),
            default: default.into(),
            description: description.into(),
            value: String::new(),
        }
    }

    pub fn choice(title: &str, choices: &[&str], description: &str) -> Self {
        Self::EnumChoiceField {
            title: title.into(),
            choices: choices.iter().map(|choice| (*choice).into()).collect(),
            description: description.into(),
            selected: 0,
        }
    }

    pub fn boolean(title: &str, description: &str) -> Self {
        Self::BooleanChoiceField {
            title: title.into(),
            description: description.into(),
            checked: false,
        }
    }

    /// Reads the value that will be passed to the command on submission
    pub fn accept(&self) -> FormValue<'_> {
        match self {
            Self::TextField { value, default, .. } if value.is_empty() => FormValue::Text(default),
            Self::TextField { value, .. } => FormValue::Text(value),
            Self::EnumChoiceField {
                choices, selected, ..
            } => FormValue::Choice(&choices[*selected]),
            Self::BooleanChoiceField { checked, .. } => FormValue::Boolean(*checked),
        }
    }

    /// Edits the selected field
    pub fn update(&mut self, action: Action) {
        match (self, action) {
            (Self::TextField { value, .. }, Action::Character(character)) => value.push(character),
            (Self::TextField { value, .. }, Action::Backspace) => {
                value.pop();
            }
            (Self::BooleanChoiceField { checked, .. }, Action::Character(' ')) => {
                *checked = !*checked;
            }
            (elem, Action::Left) => elem.previous(),
            (elem, Action::Right) => elem.next(),
            _ => (),
        }
    }

    pub fn description(&self) -> &str {
        match self {
            Self::TextField { description, .. }
            | Self::EnumChoiceField { description, .. }
            | Self::BooleanChoiceField { description, .. } => description,
        }
    }

    /// Builds a field row for the form list
    pub fn render(&self) -> ListItem<'_> {
        let title = match self {
            Self::TextField { title, .. }
            | Self::EnumChoiceField { title, .. }
            | Self::BooleanChoiceField { title, .. } => title.as_str(),
        };

        let value = match self.accept() {
            FormValue::Text("") => Span::styled("—", Style::new().dim()),
            FormValue::Text(text) => Span::raw(text),
            FormValue::Choice(choice) => Span::raw(format!("‹ {choice} ›")),
            FormValue::Boolean(checked) => Span::raw(if checked { "[x] Yes" } else { "[ ] No" }),
        };

        ListItem::new(Line::from(vec![
            Span::styled(title, Style::new().bold()),
            Span::raw("  "),
            value,
        ]))
    }

    fn next(&mut self) {
        match self {
            Self::EnumChoiceField {
                choices, selected, ..
            } => {
                *selected = (*selected + 1) % choices.len();
            }
            Self::BooleanChoiceField { checked, .. } => *checked = !*checked,
            Self::TextField { .. } => (),
        }
    }

    fn previous(&mut self) {
        match self {
            Self::EnumChoiceField {
                choices, selected, ..
            } => {
                *selected = selected.checked_sub(1).unwrap_or(choices.len() - 1);
            }
            Self::BooleanChoiceField { checked, .. } => *checked = !*checked,
            Self::TextField { .. } => (),
        }
    }
}
