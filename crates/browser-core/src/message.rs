use serde::{Deserialize, Serialize};
use crate::history::HistoryEntry;
use crate::view::{ModuleInfo, ViewMode};
use crate::window::{DockEdge, HandleSide, ResizeMode, WindowState};

/// Zentrale Nachricht, die zwischen allen Modulen ausgetauscht wird.
/// Jedes Modul kann diese enum-Varianten senden und empfangen.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BrowserMessage {
    /// Adressleiste → Framer: Neue URL wurde eingegeben, lade und rendere HTML
    Navigate { url: String },
    /// Framer → Adressleiste: Laden abgeschlossen (oder Fehler)
    LoadFinished { url: String, success: bool },
    /// Adressleiste → Framer: Roh-HTML wurde geladen, bitte in VDOM umwandeln und rendern
    RenderHtml { html: String },
    /// Framer → alle: VDOM wurde aktualisiert
    VdomUpdated,
    /// Framer → App: Gerendertes ObjectDOM als JSON (für die Anzeige)
    VdomRendered { content: String },
    /// App → dough: Neues Fenster anlegen; allowed_edges gibt an, wo es andocken darf
    CreateWindow {
        window_id: String,
        title: String,
        allowed_edges: Vec<DockEdge>,
        handle_side: HandleSide,
        width: f32,
        height: f32,
        resize_mode: ResizeMode,
        x: f32,
        y: f32,
    },
    /// App → dough: Fenstergröße ändern (Resize-Griff)
    ResizeWindow {
        window_id: String,
        width: f32,
        height: f32,
    },
    /// App → dough: Fenster verschieben (schwebend)
    MoveWindow {
        window_id: String,
        x: f32,
        y: f32,
    },
    /// App → dough: Fenster an Kante andocken
    DockWindow {
        window_id: String,
        edge: DockEdge,
    },
    /// App → dough: Fenster lösen (wieder schwebend)
    UndockWindow {
        window_id: String,
    },
    /// App → dough: Fenster schließen
    CloseWindow {
        window_id: String,
    },
    /// dough → App: Aktueller Zustand aller Fenster
    WindowsUpdated {
        windows: Vec<WindowState>,
    },
    /// history → App: Aktualisierte History (neueste zuerst)
    HistoryUpdated {
        entries: Vec<HistoryEntry>,
    },
    /// App → dough: Fenster in den Vordergrund holen (Z-Order)
    FocusWindow {
        window_id: String,
    },
    /// App → ansicht: Ansichtsmodus setzen
    SetViewMode {
        mode: ViewMode,
    },
    /// ansicht → App: Aktueller Ansichtsmodus
    ViewModeChanged {
        mode: ViewMode,
    },
    /// App → ansicht: Inhalte (Textknoten) anzeigen ja/nein
    SetShowContent {
        show: bool,
    },
    /// ansicht → App: Inhalts-Sichtbarkeit
    ContentVisibilityChanged {
        show: bool,
    },
    /// App → tagfilter: Tag in bestimmter Ansicht sichtbar schalten
    SetTagVisible {
        tag: String,
        view: ViewMode,
        visible: bool,
    },
    /// App → tagfilter: Alle Tags einer Gruppe in einer Ansicht schalten
    SetGroupVisible {
        group: String,
        view: ViewMode,
        visible: bool,
    },
    /// tagfilter → App: Tag-Sichtbarkeit geändert
    TagVisibilityChanged {
        tag: String,
        view: ViewMode,
        visible: bool,
    },
    /// Modul → App: Modul registrieren (erscheint im Fenster-Menü)
    RegisterModule {
        name: String,
    },
    /// App → menue: Menü-Panel umschalten (z. B. "Fenster", "Ansicht"); None = zu
    ToggleMenuPanel {
        panel: Option<String>,
    },
    /// menue → App: aktuell geöffnetes Menü-Panel
    MenuPanelChanged {
        panel: Option<String>,
    },
    /// App → colorpicker: Colorpicker-Modal öffnen
    OpenColorPicker,
    /// colorpicker → App: Modal geöffnet (App legt dough-Fenster an)
    ColorPickerOpened,
    /// App → colorpicker: Farbe aus Farbrad gewählt
    SetWheelColor {
        hue: f32,
        sat: f32,
    },
    /// App → colorpicker: Helligkeit geändert
    SetBrightness {
        bright: f32,
    },
    /// colorpicker → App: Primärfarbe geändert
    PrimaryColorChanged {
        r: u8,
        g: u8,
        b: u8,
    },
}
