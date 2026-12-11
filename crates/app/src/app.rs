use address_bar::AddressBar;
use ansicht::Ansicht;
use browser_core::{
    BrowserMessage, BrowserModule, ColorTarget, DockEdge, HandleSide, HistoryEntry, ModuleInfo,
    PersistedState, ViewMode, WindowState, ResizeMode, ALL_VIEW_MODES,
};

use dough::Dough;
use framer::{DomElement, DomNode, Framer, ObjectDocument};
use history::History;
use iced::widget::{button, canvas, checkbox, column, container, mouse_area, radio, row, scrollable, slider, stack, text, text_input};
use iced::{event, mouse, window, Border, Color, Element, Length, Padding, Rectangle, Shadow, Subscription, Task, Vector};
use menue::Menue;
use std::collections::{HashMap, HashSet};
use store::Store;
use tagfilter::TAG_GROUPS;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::StreamExt;

/// Abstand in px, ab dem ein Loslassen an einer Kante als Andocken gilt
const DOCK_SNAP_DISTANCE: f32 = 30.0;

pub struct App {
    url_input: String,
    status: String,
    document: Option<ObjectDocument>,
    tx_bar: mpsc::Sender<BrowserMessage>,
    tx_dough: mpsc::Sender<BrowserMessage>,
    tx_hist: mpsc::Sender<BrowserMessage>,
    tx_ans: mpsc::Sender<BrowserMessage>,
    tx_tagf: mpsc::Sender<BrowserMessage>,
    tx_menue: mpsc::Sender<BrowserMessage>,
    tx_cp: mpsc::Sender<BrowserMessage>,
    tx_store: mpsc::Sender<BrowserMessage>,
    windows: Vec<WindowState>,
    history: Vec<HistoryEntry>,
    // Ansichts-Zustand (gespiegelt aus den Modulen ansicht/tagfilter)
    mode: ViewMode,
    show_content: bool,
    tag_vis: HashMap<String, [bool; 4]>,
    collapsed: HashSet<String>,
    // Fenster-Menü
    modules: Vec<ModuleInfo>,
    menu_panel: Option<String>,
    // Farben + Colorpicker-State (HSL)
    primary_color: [u8; 3],
    bg_color: [u8; 3],
    text_color: [u8; 3],
    hsl: [f32; 3],
    cp_target: ColorTarget,
    /// generische Einstellungen (auch zukünftige Keys)
    settings: HashMap<String, serde_json::Value>,
    cursor: (f32, f32),
    window_size: (f32, f32),
    dragging: Option<DragMode>,
}

#[derive(Debug, Clone)]
enum DragMode {
    Move(String, f32, f32),
    Resize(String, f32, f32, f32, f32),
}

#[derive(Debug, Clone)]
pub enum Message {
    UrlInputChanged(String),
    UrlSubmitted,
    FocusUrlInput,
    VdomRendered(String),
    LoadFinished { url: String, success: bool },
    WindowsUpdated(Vec<WindowState>),
    HistoryUpdated(Vec<HistoryEntry>),
    HistoryEntryClicked(String),
    ViewModeChanged(ViewMode),
    ContentVisibilityChanged(bool),
    TagVisibilityChanged { tag: String, view: ViewMode, visible: bool },
    RegisterModule(String),
    SetViewMode(ViewMode),
    SetShowContent(bool),
    SetTagVisible { tag: String, view: ViewMode, visible: bool },
    SetGroupVisible { group: String, view: ViewMode, visible: bool },
    ToggleMenuPanel(String),
    MenuPanelChanged(Option<String>),
    ModuleToggled { name: String, enabled: bool },
    OpenColorPickerWith(ColorTarget),
    ColorPickerOpened,
    ColorChanged { target: ColorTarget, r: u8, g: u8, b: u8 },
    PersistedStateLoaded(PersistedState),
    HChanged(f32),
    SChanged(f32),
    LChanged(f32),
    ToggleCollapse(String),
    StartDrag(String),
    StartResize(String),
    ReleaseDrag,
    FocusWindow(String),
    CloseWindow(String),
    CursorMoved(f32, f32),
    WindowResized(f32, f32),
    Noop,
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let (tx_bar, rx_bar) = mpsc::channel::<BrowserMessage>(32);
        let (tx_framer, rx_framer) = mpsc::channel::<BrowserMessage>(32);
        let (tx_dough, rx_dough) = mpsc::channel::<BrowserMessage>(32);
        let (tx_hist, rx_hist) = mpsc::channel::<BrowserMessage>(32);
        let (tx_ans, rx_ans) = mpsc::channel::<BrowserMessage>(32);
        let (tx_tagf, rx_tagf) = mpsc::channel::<BrowserMessage>(32);
        let (tx_menue, rx_menue) = mpsc::channel::<BrowserMessage>(32);
        let (tx_cp, rx_cp) = mpsc::channel::<BrowserMessage>(32);
        let (tx_store, rx_store) = mpsc::channel::<BrowserMessage>(32);
        let (tx_app, rx_app) = mpsc::channel::<BrowserMessage>(32);

        let bar_task = Task::perform(
            async move { AddressBar.run(rx_bar, tx_framer).await },
            |_| Message::Noop,
        )
        .discard();

        let tx_app_framer = tx_app.clone();
        let framer_task = Task::perform(
            async move { Framer::new().run(rx_framer, tx_app_framer).await },
            |_| Message::Noop,
        )
        .discard();

        let tx_app_dough = tx_app.clone();
        let dough_task = Task::perform(
            async move { Dough::new().run(rx_dough, tx_app_dough).await },
            |_| Message::Noop,
        )
        .discard();

        let tx_app_hist = tx_app.clone();
        let history_task = Task::perform(
            async move { History::new().run(rx_hist, tx_app_hist).await },
            |_| Message::Noop,
        )
        .discard();

        let tx_app_ans = tx_app.clone();
        let ansicht_task = Task::perform(
            async move { Ansicht::new().run(rx_ans, tx_app_ans).await },
            |_| Message::Noop,
        )
        .discard();

        let tx_app_tagf = tx_app.clone();
        let tagfilter_task = Task::perform(
            async move { tagfilter::TagFilter::new().run(rx_tagf, tx_app_tagf).await },
            |_| Message::Noop,
        )
        .discard();

        let tx_app_menue = tx_app.clone();
        let menue_task = Task::perform(
            async move { Menue::new().run(rx_menue, tx_app_menue).await },
            |_| Message::Noop,
        )
        .discard();

        let tx_app_cp = tx_app.clone();
        let colorpicker_task = Task::perform(
            async move { colorpicker::ColorPicker::new().run(rx_cp, tx_app_cp).await },
            |_| Message::Noop,
        )
        .discard();

        let store_task = Task::perform(
            async move { Store::new().run(rx_store, tx_app.clone()).await },
            |_| Message::Noop,
        )
        .discard();

        // dough-Fenster anlegen
        let create_window_task = Task::perform(
            {
                let tx_dough = tx_dough.clone();
                async move {
                    let all_edges = vec![DockEdge::Top, DockEdge::Bottom, DockEdge::Left, DockEdge::Right];
                    let mk = |id: &str, title: &str, w: f32, h: f32, rm: ResizeMode, x: f32, y: f32| BrowserMessage::CreateWindow {
                        window_id: id.to_string(),
                        title: title.to_string(),
                        allowed_edges: all_edges.clone(),
                        handle_side: HandleSide::Left,
                        width: w,
                        height: h,
                        resize_mode: rm,
                        x,
                        y,
                    };
                    // gestaffelte Startpositionen, damit sich Fenster nicht überdecken
                    let _ = tx_dough.send(mk("address-bar", "Adressleiste", 320.0, 84.0, ResizeMode::Horizontal, 60.0, 60.0)).await;
                    let _ = tx_dough.send(mk("history", "History", 320.0, 320.0, ResizeMode::Both, 400.0, 60.0)).await;
                    let _ = tx_dough.send(mk("Ansicht", "Ansicht", 240.0, 200.0, ResizeMode::Both, 60.0, 170.0)).await;
                    let _ = tx_dough.send(mk("Tag-Filter", "Tag-Filter", 360.0, 400.0, ResizeMode::Both, 320.0, 400.0)).await;
                    let _ = tx_dough.send(mk("Einstellungen", "Einstellungen", 240.0, 160.0, ResizeMode::Both, 740.0, 60.0)).await;
                }
            },
            |_| Message::Noop,
        )
        .discard();

        let incoming = ReceiverStream::new(rx_app).filter_map(|msg| {
            match msg {
                BrowserMessage::VdomRendered { content } => Some(Message::VdomRendered(content)),
                BrowserMessage::LoadFinished { url, success } => Some(Message::LoadFinished { url, success }),
                BrowserMessage::WindowsUpdated { windows } => Some(Message::WindowsUpdated(windows)),
                BrowserMessage::HistoryUpdated { entries } => Some(Message::HistoryUpdated(entries)),
                BrowserMessage::ViewModeChanged { mode } => Some(Message::ViewModeChanged(mode)),
                BrowserMessage::ContentVisibilityChanged { show } => Some(Message::ContentVisibilityChanged(show)),
                BrowserMessage::TagVisibilityChanged { tag, view, visible } => {
                    Some(Message::TagVisibilityChanged { tag, view, visible })
                }
                BrowserMessage::RegisterModule { name } => Some(Message::RegisterModule(name)),
                BrowserMessage::MenuPanelChanged { panel } => Some(Message::MenuPanelChanged(panel)),
                BrowserMessage::ColorPickerOpened => Some(Message::ColorPickerOpened),
                BrowserMessage::ColorChanged { target, r, g, b } => {
                    Some(Message::ColorChanged { target, r, g, b })
                }
                BrowserMessage::PersistedStateLoaded { state } => {
                    Some(Message::PersistedStateLoaded(state))
                }
                _ => None,
            }
        });

        let app = Self {
            url_input: String::new(),
            status: "Bereit".to_string(),
            document: None,
            tx_bar,
            tx_dough,
            tx_hist,
            tx_ans,
            tx_tagf,
            tx_menue,
            tx_cp,
            tx_store,
            windows: Vec::new(),
            history: Vec::new(),
            mode: ViewMode::Outline,
            show_content: true,
            tag_vis: HashMap::new(),
            collapsed: HashSet::new(),
            modules: vec![
                ModuleInfo { name: "Adressleiste".to_string(), enabled: true },
                ModuleInfo { name: "History".to_string(), enabled: true },
                ModuleInfo { name: "Einstellungen".to_string(), enabled: true },
            ],
            menu_panel: None,
            primary_color: [70, 130, 230],
            bg_color: [24, 24, 27],
            text_color: [235, 235, 235],
            hsl: [210.0, 0.65, 0.55],
            cp_target: ColorTarget::Primary,
            settings: HashMap::new(),
            cursor: (0.0, 0.0),
            window_size: (800.0, 600.0),
            dragging: None,
        };

        (
            app,
            Task::batch([
                Task::stream(incoming),
                bar_task,
                framer_task,
                dough_task,
                history_task,
                ansicht_task,
                tagfilter_task,
                menue_task,
                colorpicker_task,
                store_task,
                create_window_task,
            ]),
        )
    }

    fn is_tag_visible(&self, tag: &str) -> bool {
        self.tag_vis
            .get(tag)
            .map(|v| v[self.mode.index()])
            .unwrap_or(true)
    }

    fn sync_primary_from_hsl(&mut self) {
        let (r, g, b) = colorpicker::hsl_to_rgb(self.hsl[0], self.hsl[1], self.hsl[2]);
        self.primary_color = [r, g, b];
    }

    fn send_hsl(&self) -> Task<Message> {
        let hsl = self.hsl;
        let target = self.cp_target;
        let tx = self.tx_cp.clone();
        Task::perform(
            async move {
                let _ = tx
                    .send(BrowserMessage::SetHslTarget {
                        h: hsl[0],
                        s: hsl[1],
                        l: hsl[2],
                        target,
                    })
                    .await;
            },
            |_| Message::Noop,
        )
        .discard()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::UrlInputChanged(value) => {
                self.url_input = value;
                Task::none()
            }
            Message::FocusUrlInput => text_input::focus(text_input::Id::new("url-input")),
            Message::UrlSubmitted => self.navigate(),
            Message::VdomRendered(content) => {
                self.document = serde_json::from_str::<ObjectDocument>(&content).ok();
                Task::none()
            }
            Message::LoadFinished { url, success } => {
                self.status = if success {
                    format!("Geladen: {}", url)
                } else {
                    format!("Fehler beim Laden: {}", url)
                };
                let tx = self.tx_hist.clone();
                Task::perform(
                    async move {
                        let _ = tx.send(BrowserMessage::LoadFinished { url, success }).await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::WindowsUpdated(windows) => {
                // Fenster-Menü synchronisieren: Haken aus, wenn das Fenster geschlossen wurde
                for m in self.modules.iter_mut() {
                    let wid = window_id_for_module(&m.name);
                    m.enabled = windows.iter().any(|w| w.id == wid);
                }
                if let Some(drag_id) = self.dragging.as_ref().map(|d| match d {
                    DragMode::Move(id, ..) | DragMode::Resize(id, ..) => id.clone(),
                }) {
                    let local = self
                        .windows
                        .iter()
                        .find(|w| w.id == drag_id)
                        .map(|w| (w.x, w.y, w.width, w.height));
                    self.windows = windows;
                    if let (Some(pos), Some(w)) = (local, self.windows.iter_mut().find(|w| w.id == drag_id)) {
                        w.x = pos.0;
                        w.y = pos.1;
                        w.width = pos.2;
                        w.height = pos.3;
                    }
                } else {
                    self.windows = windows;
                }
                // Fensterzustände persistieren (nicht während Drag/Resize)
                if self.dragging.is_none() {
                    let tx = self.tx_store.clone();
                    let wins = self.windows.clone();
                    return Task::perform(
                        async move {
                            let _ = tx.send(BrowserMessage::PersistWindows { windows: wins }).await;
                        },
                        |_| Message::Noop,
                    )
                    .discard();
                }
                Task::none()
            }
            Message::HistoryUpdated(entries) => {
                let tx = self.tx_store.clone();
                let ents = entries.clone();
                self.history = entries;
                Task::perform(
                    async move {
                        let _ = tx.send(BrowserMessage::PersistHistory { entries: ents }).await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::HistoryEntryClicked(url) => {
                self.url_input = url.clone();
                self.navigate()
            }
            Message::ViewModeChanged(mode) => {
                self.mode = mode;
                Task::none()
            }
            Message::ContentVisibilityChanged(show) => {
                self.show_content = show;
                Task::none()
            }
            Message::TagVisibilityChanged { tag, view, visible } => {
                let entry = self.tag_vis.entry(tag).or_insert([true; 4]);
                entry[view.index()] = visible;
                Task::none()
            }
            Message::RegisterModule(name) => {
                if !self.modules.iter().any(|m| m.name == name) {
                    self.modules.push(ModuleInfo {
                        name,
                        enabled: true,
                    });
                }
                Task::none()
            }
            Message::SetViewMode(mode) => {
                self.mode = mode;
                let tx = self.tx_ans.clone();
                Task::perform(
                    async move {
                        let _ = tx.send(BrowserMessage::SetViewMode { mode }).await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::SetShowContent(show) => {
                self.show_content = show;
                let tx = self.tx_ans.clone();
                Task::perform(
                    async move {
                        let _ = tx.send(BrowserMessage::SetShowContent { show }).await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::SetTagVisible { tag, view, visible } => {
                let entry = self.tag_vis.entry(tag.clone()).or_insert([true; 4]);
                entry[view.index()] = visible;
                let tx = self.tx_tagf.clone();
                Task::perform(
                    async move {
                        let _ = tx
                            .send(BrowserMessage::SetTagVisible { tag, view, visible })
                            .await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::SetGroupVisible { group, view, visible } => {
                if let Some((_, tags)) = TAG_GROUPS.iter().find(|(g, _)| *g == group) {
                    for tag in *tags {
                        let entry = self.tag_vis.entry(tag.to_string()).or_insert([true; 4]);
                        entry[view.index()] = visible;
                    }
                }
                let tx = self.tx_tagf.clone();
                Task::perform(
                    async move {
                        let _ = tx
                            .send(BrowserMessage::SetGroupVisible { group, view, visible })
                            .await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::ToggleMenuPanel(panel) => {
                let tx = self.tx_menue.clone();
                Task::perform(
                    async move {
                        let _ = tx
                            .send(BrowserMessage::ToggleMenuPanel {
                                panel: Some(panel),
                            })
                            .await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::MenuPanelChanged(panel) => {
                self.menu_panel = panel;
                Task::none()
            }
            Message::OpenColorPickerWith(target) => {
                self.cp_target = target;
                // aktuellen Farbwert als HSL an den Picker geben
                let hsl = self.hsl;
                let tx = self.tx_cp.clone();
                Task::perform(
                    async move {
                        let _ = tx.send(BrowserMessage::OpenColorPicker).await;
                        let _ = tx
                            .send(BrowserMessage::SetHslTarget {
                                h: hsl[0],
                                s: hsl[1],
                                l: hsl[2],
                                target,
                            })
                            .await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::PersistedStateLoaded(state) => {
                self.settings = state.settings.clone();
                // Farben aus Settings
                for (key, field) in [
                    ("primary_color", 0usize),
                    ("background_color", 1),
                    ("text_color", 2),
                ] {
                    if let Some(v) = self.settings.get(key) {
                        if let Some(arr) = v.as_array() {
                            let c: [u8; 3] = [
                                arr[0].as_u64().unwrap_or(0) as u8,
                                arr[1].as_u64().unwrap_or(0) as u8,
                                arr[2].as_u64().unwrap_or(0) as u8,
                            ];
                            match field {
                                0 => self.primary_color = c,
                                1 => self.bg_color = c,
                                _ => self.text_color = c,
                            }
                        }
                    }
                }
                // Fenster wiederherstellen (nur wenn gespeichert – sonst würden die
                // frisch angelegten Fenster überschrieben)
                let task_windows = if state.windows.is_empty() {
                    Task::none()
                } else {
                    let tx = self.tx_dough.clone();
                    let windows = state.windows.clone();
                    Task::perform(
                        async move {
                            let _ = tx.send(BrowserMessage::RestoreWindows { windows }).await;
                        },
                        |_| Message::Noop,
                    )
                    .discard()
                };
                // History wiederherstellen
                let tx = self.tx_hist.clone();
                let entries = state.history.clone();
                let task_history = Task::perform(
                    async move {
                        let _ = tx.send(BrowserMessage::RestoreHistory { entries }).await;
                    },
                    |_| Message::Noop,
                )
                .discard();
                return Task::batch([task_windows, task_history]);
            }
            Message::ColorChanged { target, r, g, b } => {
                match target {
                    ColorTarget::Primary => self.primary_color = [r, g, b],
                    ColorTarget::Background => self.bg_color = [r, g, b],
                    ColorTarget::Text => self.text_color = [r, g, b],
                }
                // Einstellung persistieren (generisch über settings-Key)
                self.settings.insert(
                    target.settings_key().to_string(),
                    serde_json::json!([r, g, b]),
                );
                let tx = self.tx_store.clone();
                let key = target.settings_key().to_string();
                Task::perform(
                    async move {
                        let _ = tx
                            .send(BrowserMessage::PersistSettings {
                                key,
                                value: serde_json::json!([r, g, b]),
                            })
                            .await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::ColorPickerOpened => {
                // Colorpicker als zentriertes Modal-Fenster (nicht andockbar)
                let (ww, wh) = self.window_size;
                let tx = self.tx_dough.clone();
                Task::perform(
                    async move {
                        let _ = tx
                            .send(BrowserMessage::CreateWindow {
                                window_id: "Colorpicker".to_string(),
                                title: "Primärfarbe".to_string(),
                                allowed_edges: vec![],
                                handle_side: HandleSide::Left,
                                width: 260.0,
                                height: 330.0,
                                resize_mode: ResizeMode::Both,
                                x: 0.0,
                                y: 0.0,
                            })
                            .await;
                        let _ = tx
                            .send(BrowserMessage::MoveWindow {
                                window_id: "Colorpicker".to_string(),
                                x: ((ww - 260.0) / 2.0).max(0.0),
                                y: ((wh - 330.0) / 2.0).max(0.0),
                            })
                            .await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }

            Message::HChanged(v) => {
                self.hsl[0] = v;
                self.sync_primary_from_hsl();
                self.send_hsl()
            }
            Message::SChanged(v) => {
                self.hsl[1] = v / 100.0;
                self.sync_primary_from_hsl();
                self.send_hsl()
            }
            Message::LChanged(v) => {
                self.hsl[2] = v / 100.0;
                self.sync_primary_from_hsl();
                self.send_hsl()
            }
            Message::ModuleToggled { name, enabled } => {
                if let Some(m) = self.modules.iter_mut().find(|m| m.name == name) {
                    m.enabled = enabled;
                }
                let tx = self.tx_dough.clone();
                Task::perform(
                    async move {
                        if enabled {
                            let all_edges = vec![DockEdge::Top, DockEdge::Bottom, DockEdge::Left, DockEdge::Right];
                            let (w, h) = match name.as_str() {
                                "Adressleiste" => (320.0, 84.0),
                                "History" => (320.0, 320.0),
                                "Ansicht" => (240.0, 200.0),
                                "Tag-Filter" => (360.0, 400.0),
                                "Einstellungen" => (240.0, 160.0),
                                _ => (300.0, 150.0),
                            };
                            let _ = tx
                                .send(BrowserMessage::CreateWindow {
                                    window_id: name.clone(),
                                    title: name.clone(),
                                    allowed_edges: all_edges,
                                    handle_side: HandleSide::Left,
                                    width: w,
                                    height: h,
                                    resize_mode: ResizeMode::Both,
                                    x: 80.0,
                                    y: 80.0,
                                })
                                .await;
                        } else {
                            let _ = tx.send(BrowserMessage::CloseWindow { window_id: name }).await;
                        }
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::ToggleCollapse(id) => {
                if !self.collapsed.remove(&id) {
                    self.collapsed.insert(id);
                }
                Task::none()
            }
            Message::StartDrag(id) => {
                if let Some(w) = self.windows.iter().find(|w| w.id == id) {
                    self.dragging = Some(DragMode::Move(id, self.cursor.0 - w.x, self.cursor.1 - w.y));
                }
                Task::none()
            }
            Message::StartResize(id) => {
                if let Some(w) = self.windows.iter().find(|w| w.id == id) {
                    self.dragging = Some(DragMode::Resize(id, w.width, w.height, self.cursor.0, self.cursor.1));
                }
                Task::none()
            }
            Message::CursorMoved(x, y) => {
                self.cursor = (x, y);
                match &self.dragging {
                    Some(DragMode::Move(id, off_x, off_y)) => {
                        let nx = (x - off_x).max(0.0);
                        let ny = (y - off_y).max(0.0);
                        if let Some(w) = self.windows.iter_mut().find(|w| &w.id == id) {
                            w.x = nx;
                            w.y = ny;
                        }
                        let id = id.clone();
                        let tx = self.tx_dough.clone();
                        return Task::perform(
                            async move {
                                let _ = tx.send(BrowserMessage::MoveWindow { window_id: id, x: nx, y: ny }).await;
                            },
                            |_| Message::Noop,
                        )
                        .discard();
                    }
                    Some(DragMode::Resize(id, start_w, start_h, start_x, start_y)) => {
                        let mode = self
                            .windows
                            .iter()
                            .find(|w| &w.id == id)
                            .map(|w| w.resize_mode)
                            .unwrap_or(ResizeMode::Both);
                        // nur erlaubte Achsen skalieren
                        let nw = match mode {
                            ResizeMode::Vertical => *start_w,
                            _ => (start_w + (x - start_x)).max(100.0),
                        };
                        let nh = match mode {
                            ResizeMode::Horizontal => *start_h,
                            _ => (start_h + (y - start_y)).max(40.0),
                        };
                        if let Some(w) = self.windows.iter_mut().find(|w| &w.id == id) {
                            w.width = nw;
                            w.height = nh;
                        }
                        let id = id.clone();
                        let tx = self.tx_dough.clone();
                        return Task::perform(
                            async move {
                                let _ = tx
                                    .send(BrowserMessage::ResizeWindow { window_id: id, width: nw, height: nh })
                                    .await;
                            },
                            |_| Message::Noop,
                        )
                        .discard();
                    }
                    None => {}
                }
                Task::none()
            }
            Message::ReleaseDrag => {
                // Klick außerhalb des Menüs klappt es zu
                if self.menu_panel.is_some() {
                    let (cx, cy) = self.cursor;
                    let inside = cx >= 8.0 && cx <= 248.0 && cy >= 34.0;
                    if !inside {
                        self.menu_panel = None;
                        let tx = self.tx_menue.clone();
                        return Task::perform(
                            async move {
                                let _ = tx.send(BrowserMessage::ToggleMenuPanel { panel: None }).await;
                            },
                            |_| Message::Noop,
                        )
                        .discard();
                    }
                }
                if let Some(DragMode::Move(id, _, _)) = self.dragging.take() {
                    if let Some(w) = self.windows.iter().find(|w| w.id == id).cloned() {
                        let (cw, ch) = self.cursor;
                        let (ww, wh) = self.window_size;
                        let edge = if cw < DOCK_SNAP_DISTANCE && w.allowed_edges.contains(&DockEdge::Left) {
                            Some(DockEdge::Left)
                        } else if ww - cw < DOCK_SNAP_DISTANCE && w.allowed_edges.contains(&DockEdge::Right) {
                            Some(DockEdge::Right)
                        } else if ch < DOCK_SNAP_DISTANCE && w.allowed_edges.contains(&DockEdge::Top) {
                            Some(DockEdge::Top)
                        } else if wh - ch < DOCK_SNAP_DISTANCE && w.allowed_edges.contains(&DockEdge::Bottom) {
                            Some(DockEdge::Bottom)
                        } else {
                            None
                        };
                        if let Some(edge) = edge {
                            let tx = self.tx_dough.clone();
                            return Task::perform(
                                async move {
                                    let _ = tx
                                        .send(BrowserMessage::DockWindow { window_id: id, edge })
                                        .await;
                                },
                                |_| Message::Noop,
                            )
                            .discard();
                        }
                    }
                } else {
                    self.dragging = None;
                }
                Task::none()
            }
            Message::FocusWindow(id) => {
                let tx = self.tx_dough.clone();
                Task::perform(
                    async move {
                        let _ = tx.send(BrowserMessage::FocusWindow { window_id: id }).await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::CloseWindow(id) => {
                let tx = self.tx_dough.clone();
                Task::perform(
                    async move {
                        let _ = tx.send(BrowserMessage::CloseWindow { window_id: id }).await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::WindowResized(w, h) => {
                self.window_size = (w, h);
                Task::none()
            }
            Message::Noop => Task::none(),
        }
    }

    fn navigate(&mut self) -> Task<Message> {
        let url = self.url_input.clone();
        if url.is_empty() {
            return Task::none();
        }
        self.status = format!("Lade {}...", url);
        self.document = None;
        let tx = self.tx_bar.clone();
        Task::perform(
            async move {
                let _ = tx.send(BrowserMessage::Navigate { url }).await;
            },
            |_| Message::Noop,
        )
        .discard()
    }

    pub fn view(&self) -> Element<'_, Message> {
        // Menü als Leiste am oberen Bildschirmrand (Text-Menüpunkt, kein Button)
        let menu = container(
            row![mouse_area(
                container(text("Fenster").size(13))
                    .padding(iced::Padding { top: 4.0, right: 12.0, bottom: 4.0, left: 12.0 })
                    .style(|theme: &iced::Theme| container::Style {
                        background: Some(iced::Background::Color(theme.palette().primary)),
                        border: Border { radius: 3.0.into(), ..Border::default() },
                        ..container::Style::default()
                    }),
            )
            .on_press(Message::ToggleMenuPanel("Fenster".to_string()))]
            .spacing(2),
        )
        .width(Length::Fill)
        .style(|theme: &iced::Theme| container::Style {
            background: Some(iced::Background::Color(theme.palette().background)),
            border: Border {
                color: theme.palette().text,
                width: 0.0,
                radius: 0.0.into(),
            },
            ..container::Style::default()
        });

        // Fenster nach Dock-Position aufteilen
        let mut top = row![].spacing(4);
        let mut bottom = row![].spacing(4);
        let mut left = column![].spacing(4);
        let mut right = column![].spacing(4);
        let mut floating: Vec<&WindowState> = Vec::new();
        for w in &self.windows {
            match w.docked {
                Some(DockEdge::Top) => top = top.push(self.view_window(w)),
                Some(DockEdge::Bottom) => bottom = bottom.push(self.view_window(w)),
                Some(DockEdge::Left) => left = left.push(self.view_window(w)),
                Some(DockEdge::Right) => right = right.push(self.view_window(w)),
                None => floating.push(w),
            }
        }

        let doc_view: Element<'_, Message> = match &self.document {
            Some(doc) => scrollable(self.view_document(&doc.root))
                .height(Length::Fill)
                .into(),
            None => scrollable(text("Noch keine Seite geladen."))
                .height(Length::Fill)
                .into(),
        };
        let content_area = column![text(&self.status), doc_view].spacing(10);

        let middle = row![left, container(content_area).width(Length::Fill), right].spacing(4);
        let base = column![menu, top, middle, bottom].spacing(4).padding(10);

        let mut layers: Vec<Element<'_, Message>> = vec![base.into()];
        for w in floating {
            layers.push(
                container(self.view_window(w))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(Padding {
                        top: w.y,
                        left: w.x,
                        right: 0.0,
                        bottom: 0.0,
                    })
                    .align_x(iced::alignment::Horizontal::Left)
                    .align_y(iced::alignment::Vertical::Top)
                    .into(),
            );
        }

        // Ausgeklapptes Menü-Panel als oberstes Overlay über allen Fenstern, mit leichtem Schatten
        if let Some(panel) = &self.menu_panel {
            let content: Element<'_, Message> = match panel.as_str() {
                "Fenster" => {
                    let mut col = column![text("Module").size(13)].spacing(4).padding(8);
                    for m in &self.modules {
                        col = col.push(
                            checkbox(&m.name, m.enabled).on_toggle(move |on| {
                                Message::ModuleToggled {
                                    name: m.name.clone(),
                                    enabled: on,
                                }
                            }),
                        );
                    }
                    col.into()
                }
                "Ansicht" => column![
                    text("Ansicht").size(13),
                    text("Primärfarbe: siehe Einstellungen-Fenster").size(11),
                ]
                .spacing(6)
                .padding(8)
                .into(),
                _ => text(panel).into(),
            };
            layers.push(
                container(
                    container(content)
                        .width(Length::Fixed(240.0))
                        .style(|theme: &iced::Theme| container::Style {
                            background: Some(iced::Background::Color(theme.palette().background)),
                            border: Border {
                                color: theme.palette().text,
                                width: 1.0,
                                radius: 4.0.into(),
                            },
                            shadow: Shadow {
                                color: Color::from_rgba(0.0, 0.0, 0.0, 0.35),
                                offset: Vector::new(0.0, 3.0),
                                blur_radius: 10.0,
                            },
                            ..container::Style::default()
                        }),
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(Padding {
                    top: 34.0,
                    left: 8.0,
                    right: 0.0,
                    bottom: 0.0,
                })
                .align_x(iced::alignment::Horizontal::Left)
                .align_y(iced::alignment::Vertical::Top)
                .into(),
            );
        }
        stack(layers).into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        event::listen_with(|event, _status, _id| match event {
            event::Event::Mouse(mouse::Event::CursorMoved { position }) => {
                Some(Message::CursorMoved(position.x, position.y))
            }
            event::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                Some(Message::ReleaseDrag)
            }
            event::Event::Window(window::Event::Resized(size)) => {
                Some(Message::WindowResized(size.width, size.height))
            }
            _ => None,
        })
    }

    fn view_window<'a>(&'a self, win: &'a WindowState) -> Element<'a, Message> {
        // Anfasser nimmt die gesamte Höhe (links) bzw. Breite (oben) des Fensters ein
        let (handle_width, handle_height) = match win.handle_side {
            HandleSide::Top => (Length::Fill, Length::Shrink),
            HandleSide::Left => (Length::Fixed(18.0), Length::Fill),
        };
        let handle = mouse_area(
            container(grip_pattern(win.handle_side))
                .width(handle_width)
                .height(handle_height)
                .padding(4)
                .style(|theme: &iced::Theme| container::Style {
                    border: Border {
                        color: theme.palette().text,
                        width: 1.0,
                        radius: 3.0.into(),
                    },
                    ..container::Style::default()
                }),
        )
        .on_press(Message::StartDrag(win.id.clone()));

        // kreisförmiger Schließen-Button
        let close_btn = button(text("X").size(11))
            .on_press(Message::CloseWindow(win.id.clone()))
            .padding(5)
            .style(|theme: &iced::Theme, _status| iced::widget::button::Style {
                background: Some(iced::Background::Color(theme.palette().primary)),
                border: Border {
                    radius: 999.0.into(),
                    ..Border::default()
                },
                ..iced::widget::button::Style::default()
            });
        // Klick auf die Kopfzeile holt das Fenster in den Vordergrund
        // (nicht um den ganzen Inhalt, damit Eingabefelder klickbar bleiben)
        let header = mouse_area(
            row![text(&win.title).size(12), iced::widget::horizontal_space(), close_btn].padding(
                iced::Padding { top: 2.0, right: 6.0, bottom: 2.0, left: 6.0 },
            ),
        )
        .on_press(Message::FocusWindow(win.id.clone()));

        let content: Element<'a, Message> = if win.id == "address-bar" {
            // explizite ID + Fokus per Klick, damit die Eingabe sicher angenommen wird
            let input_id = text_input::Id::new("url-input");
            mouse_area(
                text_input("URL eingeben...", &self.url_input)
                    .id(input_id.clone())
                    .on_input(Message::UrlInputChanged)
                    .on_submit(Message::UrlSubmitted)
                    .size(16)
                    .padding(10)
                    .width(Length::Fill),
            )
            .on_press(Message::FocusUrlInput)
            .into()
        } else if win.id == "history" {
            let mut list = column![].spacing(2).padding(4);
            if self.history.is_empty() {
                list = list.push(text("Noch keine Seiten besucht.").size(12));
            }
            for entry in &self.history {
                list = list.push(
                    button(text(&entry.url).size(12))
                        .on_press(Message::HistoryEntryClicked(entry.url.clone()))
                        .width(Length::Fill),
                );
            }
            list.into()
        } else if win.id == "Ansicht" {
            self.view_ansicht_panel()
        } else if win.id == "Tag-Filter" {
            self.view_tagfilter_panel()
        } else if win.id == "Colorpicker" {
            self.view_colorpicker_panel()
        } else if win.id == "Einstellungen" {
            column![
                button(text("Primärfarbe")).on_press(Message::OpenColorPickerWith(ColorTarget::Primary)),
                button(text("Hintergrundfarbe")).on_press(Message::OpenColorPickerWith(ColorTarget::Background)),
                button(text("Textfarbe")).on_press(Message::OpenColorPickerWith(ColorTarget::Text)),
            ]
            .spacing(6)
            .padding(8)
            .into()
        } else {
            container(text(&win.title)).padding(8).into()
        };

        // Resize-Griff rechts unten mit Richtungs-Icon (↔ / ↕ / ⤡ als Canvas)
        let resize_grip = mouse_area(
            container(
                canvas::Canvas::new(ResizeIcon { mode: win.resize_mode })
                    .width(Length::Fixed(14.0))
                    .height(Length::Fixed(14.0)),
            )
            .padding(2)
            .style(|theme: &iced::Theme| container::Style {
                border: Border {
                    color: theme.palette().primary,
                    width: 1.0,
                    radius: 2.0.into(),
                },
                ..container::Style::default()
            }),
        )
        .on_press(Message::StartResize(win.id.clone()));
        let resize_row = row![iced::widget::horizontal_space(), resize_grip];

        let inner: Element<'a, Message> = column![header, content, resize_row].spacing(2).into();
        let body: Element<'a, Message> = match win.handle_side {
            HandleSide::Top => column![handle, inner].spacing(2).into(),
            HandleSide::Left => row![handle, inner].spacing(2).into(),
        };

        container(body)
            .width(Length::Fixed(win.width))
            .max_height(win.height)
            .style(|theme: &iced::Theme| container::Style {
                background: Some(iced::Background::Color(theme.palette().background)),
                border: Border {
                    color: theme.palette().text,
                    width: 1.0,
                    radius: 4.0.into(),
                },
                ..container::Style::default()
            })
            .into()
    }

    /// Inhalt des Ansicht-Fensters: 4 Ansichts-Radios + Inhalts-Haken.
    fn view_ansicht_panel<'a>(&'a self) -> Element<'a, Message> {
        let mut col = column![text("Ansicht").size(14)].spacing(6).padding(8);
        for mode in ALL_VIEW_MODES {
            col = col.push(
                radio(mode.label(), mode, Some(self.mode), Message::SetViewMode).size(14),
            );
        }
        col = col.push(
            checkbox("Inhalte anzeigen", self.show_content)
                .on_toggle(Message::SetShowContent)
                .size(14),
        );
        col.into()
    }

    /// Inhalt des Tag-Filter-Fensters: thematische Gruppen, je Tag 4 Haken (pro Ansicht).
    fn view_tagfilter_panel<'a>(&'a self) -> Element<'a, Message> {
        let mut col = column![].spacing(6).padding(8);
        // Kopf: 4 Haken-Spaltenbeschriftung
        let mut head = row![text("Tag").width(Length::Fixed(90.0))].spacing(4);
        for mode in ALL_VIEW_MODES {
            head = head.push(text(mode.label()).size(10).width(Length::Fixed(52.0)));
        }
        col = col.push(head);
        for (group, tags) in TAG_GROUPS {
            // Gruppen-Zeile: Name + 4 Gruppen-Haken
            let mut grow = row![text(*group).size(12).width(Length::Fixed(90.0))].spacing(4);
            for mode in ALL_VIEW_MODES {
                let all_visible = tags.iter().all(|t| {
                    self.tag_vis
                        .get(*t)
                        .map(|v| v[mode.index()])
                        .unwrap_or(true)
                });
                let g = group.to_string();
                grow = grow.push(
                    checkbox("", all_visible)
                        .on_toggle(move |on| Message::SetGroupVisible {
                            group: g.clone(),
                            view: mode,
                            visible: on,
                        })
                        .size(12)
                        .width(Length::Fixed(52.0)),
                );
            }
            col = col.push(grow);
            for tag in *tags {
                let mut trow = row![text(*tag).size(11).width(Length::Fixed(90.0))].spacing(4);
                for mode in ALL_VIEW_MODES {
                    let visible = self.is_tag_visible(tag);
                    let tag = tag.to_string();
                    trow = trow.push(
                        checkbox("", visible)
                            .on_toggle(move |on| Message::SetTagVisible {
                                tag: tag.clone(),
                                view: mode,
                                visible: on,
                            })
                            .size(11)
                            .width(Length::Fixed(52.0)),
                    );
                }
                col = col.push(trow);
            }
        }
        scrollable(col).height(Length::Fill).into()
    }

    /// Colorpicker: drei Range-Slider (H, S, L) + Farbfeld in Echtzeit + Hex-Anzeige.
    fn view_colorpicker_panel<'a>(&'a self) -> Element<'a, Message> {
        let [r, g, b] = self.primary_color;
        let field = container(text(""))
            .width(Length::Fill)
            .height(Length::Fixed(36.0))
            .style(move |_t: &iced::Theme| container::Style {
                background: Some(iced::Background::Color(Color::from_rgb8(r, g, b))),
                border: Border {
                    color: Color::BLACK,
                    width: 1.0,
                    radius: 3.0.into(),
                },
                ..container::Style::default()
            });
        column![
            field,
            row![text("H").size(12).width(Length::Fixed(14.0)), slider(0.0..=360.0, self.hsl[0], Message::HChanged).width(Length::Fill)].spacing(8),
            row![text("S").size(12).width(Length::Fixed(14.0)), slider(0.0..=100.0, self.hsl[1] * 100.0, Message::SChanged).width(Length::Fill)].spacing(8),
            row![text("L").size(12).width(Length::Fixed(14.0)), slider(0.0..=100.0, self.hsl[2] * 100.0, Message::LChanged).width(Length::Fill)].spacing(8),
            text(format!("#{:02X}{:02X}{:02X}", r, g, b)).size(12),
        ]
        .spacing(8)
        .padding(8)
        .into()
    }

    /// Rendert das ObjectDocument in der aktuellen Ansicht.
    /// Theme mit dynamischer Primärfarbe (für alle aktiven Elemente).
    pub fn theme(&self) -> iced::Theme {
        let mut palette = iced::Theme::Dark.palette();
        let [r, g, b] = self.primary_color;
        palette.primary = Color::from_rgb8(r, g, b);
        let [br, bg, bb] = self.bg_color;
        palette.background = Color::from_rgb8(br, bg, bb);
        let [tr, tg, tb] = self.text_color;
        palette.text = Color::from_rgb8(tr, tg, tb);
        iced::Theme::custom("block".to_string(), palette)
    }

    fn view_document<'a>(&'a self, root: &'a DomElement) -> Element<'a, Message> {
        match self.mode {
            ViewMode::Outline => view_outline(root, self),
            ViewMode::Tree => view_tree(root, self, 0),
            ViewMode::Graph => {
                let mut s = String::new();
                graph_lines(root, self, 0, &mut s);
                scrollable(text(s).font(iced::Font::MONOSPACE).size(12))
                    .height(Length::Fill)
                    .into()
            }
            ViewMode::Webpage => view_webpage(root, self),
        }
    }
}

/// Ein einzelner Raster-Punkt des Anfassers.
fn grip_dot<'a>() -> container::Container<'a, Message> {
    container(text(""))
        .width(Length::Fixed(3.0))
        .height(Length::Fixed(3.0))
        .style(|t: &iced::Theme| container::Style {
            background: Some(iced::Background::Color(t.palette().primary)),
            ..container::Style::default()
        })
}

fn grip_pattern<'a>(side: HandleSide) -> Element<'a, Message> {
    let dot = grip_dot;
    match side {
        HandleSide::Top => column![
            row![dot(), dot(), dot(), dot(), dot(), dot()].spacing(3),
            row![dot(), dot(), dot(), dot(), dot(), dot()].spacing(3),
        ]
        .spacing(3)
        .into(),
        HandleSide::Left => row![
            column![dot(), dot(), dot(), dot(), dot(), dot()].spacing(3),
            column![dot(), dot(), dot(), dot(), dot(), dot()].spacing(3),
        ]
        .spacing(3)
        .into(),
    }
}

fn tag_visible(app: &App, el: &DomElement) -> bool {
    app.is_tag_visible(&el.kind.tag_name())
}

/// Ansicht „Umrisse": Elemente als Kästen mit Rahmen + Padding.
fn view_outline<'a>(el: &'a DomElement, app: &'a App) -> Element<'a, Message> {
    if !tag_visible(app, el) {
        // Tag in dieser Ansicht ausgeblendet: nur Kinder rendern
        let mut col = column![].spacing(4);
        for child in &el.children {
            if let Some(child_el) = renderable_child(child, app) {
                col = col.push(child_el);
            }
        }
        return col.into();
    }
    let label = format!("<{} >  id={}  class={:?}", el.kind.tag_name(), el.id, el.kind);
    let mut col = column![text(label)].spacing(4).padding(8);
    for child in &el.children {
        match child {
            DomNode::Element(child_el) => col = col.push(view_outline(child_el, app)),
            DomNode::Text(t) => {
                if app.show_content {
                    col = col.push(text(t.trim().to_string()));
                }
            }
        }
    }
    container(col)
        .style(|theme: &iced::Theme| container::Style {
            border: Border {
                color: theme.palette().text,
                width: 1.0,
                radius: 4.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn renderable_child<'a>(node: &'a DomNode, app: &'a App) -> Option<Element<'a, Message>> {
    match node {
        DomNode::Element(el) => Some(view_outline(el, app)),
        DomNode::Text(t) if app.show_content => Some(text(t.trim().to_string()).into()),
        _ => None,
    }
}

/// Ansicht „Baum": auf-/zuklappbar wie im Firefox Inspector.
fn view_tree<'a>(el: &'a DomElement, app: &'a App, depth: usize) -> Element<'a, Message> {
    if !tag_visible(app, el) {
        let mut col = column![].spacing(2);
        for child in &el.children {
            match child {
                DomNode::Element(c) => col = col.push(view_tree(c, app, depth)),
                DomNode::Text(t) if app.show_content => {
                    col = col.push(text(format!("{}\"{}\"", "  ".repeat(depth), t.trim())).size(12));
                }
                _ => {}
            }
        }
        return col.into();
    }
    let collapsed = app.collapsed.contains(&el.id);
    let arrow = if collapsed { "▸" } else { "▾" };
    let header = row![
        button(text(arrow).size(11))
            .on_press(Message::ToggleCollapse(el.id.clone()))
            .padding(0),
        text(format!("<{} id={}>", el.kind.tag_name(), el.id)).size(12),
    ]
    .spacing(4);
    let mut col = column![header].spacing(2).padding(iced::Padding {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: depth as f32 * 14.0,
    });
    if !collapsed {
        for child in &el.children {
            match child {
                DomNode::Element(c) => col = col.push(view_tree(c, app, depth + 1)),
                DomNode::Text(t) if app.show_content => {
                    col = col.push(text(format!("{}\"{}\"", "  ".repeat(depth + 1), t.trim())).size(12));
                }
                _ => {}
            }
        }
    }
    col.into()
}

/// Ansicht „Graph": Knoten (●) mit Verbindungen (└─→).
fn graph_lines(el: &DomElement, app: &App, depth: usize, out: &mut String) {
    if !tag_visible(app, el) {
        for child in &el.children {
            if let DomNode::Element(c) = child {
                graph_lines(c, app, depth, out);
            }
        }
        return;
    }
    let indent = "  ".repeat(depth);
    out.push_str(&format!("{}● [{}] <{}>\n", indent, el.id, el.kind.tag_name()));
    let kids: Vec<&DomElement> = el.children.iter().filter_map(|c| match c {
        DomNode::Element(e) if tag_visible(app, e) => Some(e),
        _ => None,
    }).collect();
    for (i, c) in kids.iter().enumerate() {
        let last = i == kids.len() - 1;
        out.push_str(&format!("{}  {}→\n", indent, if last { "└" } else { "├" }));
        graph_lines(c, app, depth + 1, out);
    }
    if app.show_content {
        for child in &el.children {
            if let DomNode::Text(t) = child {
                if !t.trim().is_empty() {
                    out.push_str(&format!("{}  \"{}\"\n", indent, t.trim()));
                }
            }
        }
    }
}

/// Ansicht „Webseite": normale Text-Darstellung ohne Rahmen.
fn view_webpage<'a>(el: &'a DomElement, app: &'a App) -> Element<'a, Message> {
    if !tag_visible(app, el) {
        let mut col = column![].spacing(6);
        for child in &el.children {
            match child {
                DomNode::Element(c) => col = col.push(view_webpage(c, app)),
                DomNode::Text(t) if app.show_content => {
                    col = col.push(text(t.trim().to_string()));
                }
                _ => {}
            }
        }
        return col.into();
    }
    let tag = el.kind.tag_name();
    match el.kind {
        framer::ElementKind::Title => {
            let txt = el.children.iter().filter_map(|c| match c {
                DomNode::Text(t) => Some(t.trim().to_string()),
                _ => None,
            }).collect::<String>();
            text(txt).size(24).into()
        }
        framer::ElementKind::P => {
            let mut col = column![].spacing(4);
            for child in &el.children {
                match child {
                    DomNode::Element(c) => col = col.push(view_webpage(c, app)),
                    DomNode::Text(t) if app.show_content => col = col.push(text(t.trim().to_string())),
                    _ => {}
                }
            }
            col.into()
        }
        framer::ElementKind::Header | framer::ElementKind::Footer => {
            let mut col = column![].spacing(4);
            for child in &el.children {
                if let DomNode::Element(c) = child {
                    col = col.push(view_webpage(c, app));
                } else if let DomNode::Text(t) = child {
                    if app.show_content {
                        col = col.push(text(t.trim().to_string()).size(14));
                    }
                }
            }
            container(col.padding(8))
                .style(|theme: &iced::Theme| container::Style {
                    border: Border {
                        color: theme.palette().text,
                        width: 1.0,
                        radius: 0.0.into(),
                    },
                    ..container::Style::default()
                })
                .into()
        }
        _ => {
            let mut col = column![].spacing(6);
            for child in &el.children {
                match child {
                    DomNode::Element(c) => col = col.push(view_webpage(c, app)),
                    DomNode::Text(t) if app.show_content => col = col.push(text(t.trim().to_string())),
                    _ => {}
                }
            }
            col.into()
        }
    }
}

/// Richtungs-Icon für den Resize-Griff: ↔ horizontal, ↕ vertikal, ⤡ beides (als Linien gezeichnet).
struct ResizeIcon {
    mode: ResizeMode,
}

impl canvas::Program<Message> for ResizeIcon {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        _event: canvas::Event,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> (event::Status, Option<Message>) {
        (event::Status::Ignored, None)
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        use iced::widget::canvas::{Frame, Path};
        let mut frame = Frame::new(renderer, bounds.size());
        let c = theme.palette().primary;
        let w = bounds.width;
        let h = bounds.height;
        let mut line = |x0: f32, y0: f32, x1: f32, y1: f32| {
            frame.stroke(
                &Path::line(iced::Point::new(x0, y0), iced::Point::new(x1, y1)),
                canvas::Stroke::default().with_color(c).with_width(1.5),
            );
        };
        match self.mode {
            ResizeMode::Horizontal => {
                line(1.0, h / 2.0, w - 1.0, h / 2.0);
                line(3.0, h / 2.0 - 2.5, 1.0, h / 2.0);
                line(3.0, h / 2.0 + 2.5, 1.0, h / 2.0);
                line(w - 3.0, h / 2.0 - 2.5, w - 1.0, h / 2.0);
                line(w - 3.0, h / 2.0 + 2.5, w - 1.0, h / 2.0);
            }
            ResizeMode::Vertical => {
                line(w / 2.0, 1.0, w / 2.0, h - 1.0);
                line(w / 2.0 - 2.5, 3.0, w / 2.0, 1.0);
                line(w / 2.0 + 2.5, 3.0, w / 2.0, 1.0);
                line(w / 2.0 - 2.5, h - 3.0, w / 2.0, h - 1.0);
                line(w / 2.0 + 2.5, h - 3.0, w / 2.0, h - 1.0);
            }
            ResizeMode::Both => {
                line(1.0, h - 1.0, w - 1.0, 1.0);
                line(w - 5.0, 1.0, w - 1.0, 1.0);
                line(w - 1.0, 5.0, w - 1.0, 1.0);
            }
        }
        vec![frame.into_geometry()]
    }
}

/// Ordnet einem Modulnamen seine dough-Fenster-ID zu.
fn window_id_for_module(name: &str) -> String {
    match name {
        "Adressleiste" => "address-bar".to_string(),
        "History" => "history".to_string(),
        other => other.to_string(),
    }
}
