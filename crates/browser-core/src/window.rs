use serde::{Deserialize, Serialize};

/// Kante des Programmfensters, an die ein dough-Fenster andocken kann.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockEdge {
    Top,
    Bottom,
    Left,
    Right,
}

/// Seite des Fenster-Anfassers (gerasterte Fläche zum Verschieben).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HandleSide {
    Top,
    Left,
}

/// In welchen Richtungen ein Fenster skaliert werden darf.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResizeMode {
    Horizontal,
    Vertical,
    Both,
}

/// Zustand eines dough-Fensters, wie er an die App gemeldet wird.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowState {
    pub id: String,
    pub title: String,
    /// Position des schwebenden Fensters (Pixel, linke obere Ecke)
    pub x: f32,
    pub y: f32,
    /// Größe des Fensters (skalierbar per Resize-Griff)
    pub width: f32,
    pub height: f32,
    pub resize_mode: ResizeMode,
    /// angedockte Kante, sonst schwebend
    pub docked: Option<DockEdge>,
    /// Kanten, an die dieses Fenster andocken darf
    pub allowed_edges: Vec<DockEdge>,
    pub handle_side: HandleSide,
}
