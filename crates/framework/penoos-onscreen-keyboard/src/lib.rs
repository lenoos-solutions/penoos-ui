//! Onscreen keyboard layouts and key events.
#![allow(missing_docs)]

/// A keyboard key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Key {
    Text(String),
    Enter,
    Backspace,
    Tab,
    Shift,
    Language,
}

/// A keyboard row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub keys: Vec<Key>,
}

/// A keyboard layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub locale: String,
    pub rows: Vec<Row>,
}
impl Layout {
    pub fn en() -> Self {
        Self {
            locale: "en-US".into(),
            rows: vec![
                Row {
                    keys: "qwertyuiop"
                        .chars()
                        .map(|c| Key::Text(c.to_string()))
                        .collect(),
                },
                Row {
                    keys: "asdfghjkl"
                        .chars()
                        .map(|c| Key::Text(c.to_string()))
                        .collect(),
                },
                Row {
                    keys: "zxcvbnm"
                        .chars()
                        .map(|c| Key::Text(c.to_string()))
                        .collect(),
                },
            ],
        }
    }
    pub fn fa() -> Self {
        Self {
            locale: "fa-IR".into(),
            rows: vec![
                Row {
                    keys: "ضصثقفغعهخحجچ"
                        .chars()
                        .map(|c| Key::Text(c.to_string()))
                        .collect(),
                },
                Row {
                    keys: "شسیبلاتنمکگ"
                        .chars()
                        .map(|c| Key::Text(c.to_string()))
                        .collect(),
                },
            ],
        }
    }
}
