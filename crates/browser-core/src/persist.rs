use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use crate::history::HistoryEntry;
use crate::window::WindowState;

/// Was dauerhaft gespeichert wird (settings.json).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PersistedState {
    /// generische Einstellungen (auch zukünftige): key → value
    pub settings: HashMap<String, Value>,
    pub windows: Vec<WindowState>,
    pub history: Vec<HistoryEntry>,
}

/// Welches Element die Colorpicker-Farbe setzt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorTarget {
    Primary,
    Background,
    Text,
}

impl ColorTarget {
    pub fn settings_key(&self) -> &'static str {
        match self {
            ColorTarget::Primary => "primary_color",
            ColorTarget::Background => "background_color",
            ColorTarget::Text => "text_color",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ColorTarget::Primary => "Primärfarbe",
            ColorTarget::Background => "Hintergrundfarbe",
            ColorTarget::Text => "Textfarbe",
        }
    }
}
