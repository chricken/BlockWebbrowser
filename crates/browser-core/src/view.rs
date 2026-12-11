use serde::{Deserialize, Serialize};

/// Ansichts-Modus des Framer-Inhalts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewMode {
    /// Umrisse: Elemente als Kästen mit Rahmen
    Outline,
    /// Baum: auf-/zuklappbare Baumansicht wie im Firefox Inspector
    Tree,
    /// Graph: Knoten mit Verbindungen
    Graph,
    /// Webseite: normale Webseiten-Darstellung
    Webpage,
}

pub const ALL_VIEW_MODES: [ViewMode; 4] = [
    ViewMode::Outline,
    ViewMode::Tree,
    ViewMode::Graph,
    ViewMode::Webpage,
];

impl ViewMode {
    pub fn label(&self) -> &'static str {
        match self {
            ViewMode::Outline => "Umrisse",
            ViewMode::Tree => "Baum",
            ViewMode::Graph => "Graph",
            ViewMode::Webpage => "Webseite",
        }
    }

    pub fn index(&self) -> usize {
        match self {
            ViewMode::Outline => 0,
            ViewMode::Tree => 1,
            ViewMode::Graph => 2,
            ViewMode::Webpage => 3,
        }
    }
}

/// Ein registriertes Modul (für das Fenster-Menü).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleInfo {
    pub name: String,
    pub enabled: bool,
}
