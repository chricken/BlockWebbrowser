use address_bar::AddressBar;
use browser_core::{
    BrowserMessage, BrowserModule, DockEdge, HandleSide, HistoryEntry, WindowState,
};
use dough::Dough;
use framer::{DomElement, DomNode, Framer, ObjectDocument};
use history::History;
use iced::widget::{column, container, mouse_area, row, scrollable, stack, text, text_input};
use iced::{event, mouse, window, Alignment, Border, Element, Length, Padding, Subscription, Task};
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
    windows: Vec<WindowState>,
    history: Vec<HistoryEntry>,
    cursor: (f32, f32),
    window_size: (f32, f32),
    /// Drag-Modus: Fenster verschieben oder Größe ändern
    dragging: Option<DragMode>,
}

#[derive(Debug, Clone)]
enum DragMode {
    /// Verschieben: (window_id, Offset Cursor→Fensterposition)
    Move(String, f32, f32),
    /// Größe ändern: (window_id, Start-Breite, Start-Höhe, Cursor-Start)
    Resize(String, f32, f32, f32, f32),
}

#[derive(Debug, Clone)]
pub enum Message {
    UrlInputChanged(String),
    UrlSubmitted,
    VdomRendered(String),
    LoadFinished { url: String, success: bool },
    WindowsUpdated(Vec<WindowState>),
    HistoryUpdated(Vec<HistoryEntry>),
    HistoryEntryClicked(String),
    StartDrag(String),
    StartResize(String),
    ReleaseDrag,
    CloseWindow(String),
    CursorMoved(f32, f32),
    WindowResized(f32, f32),
    Noop,
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        // Modul-Kanäle: App → Adressleiste → Framer → App; App → dough → App
        let (tx_bar, rx_bar) = mpsc::channel::<BrowserMessage>(32);
        let (tx_framer, rx_framer) = mpsc::channel::<BrowserMessage>(32);
        let (tx_dough, rx_dough) = mpsc::channel::<BrowserMessage>(32);
        let (tx_hist, rx_hist) = mpsc::channel::<BrowserMessage>(32);
        let (tx_app, rx_app) = mpsc::channel::<BrowserMessage>(32);

        let bar_task = Task::perform(
            async move {
                AddressBar.run(rx_bar, tx_framer).await;
            },
            |_| Message::Noop,
        )
        .discard();

        let tx_app_framer = tx_app.clone();
        let framer_task = Task::perform(
            async move {
                Framer::new().run(rx_framer, tx_app_framer).await;
            },
            |_| Message::Noop,
        )
        .discard();

        let tx_app_dough = tx_app.clone();
        let dough_task = Task::perform(
            async move {
                Dough::new().run(rx_dough, tx_app_dough).await;
            },
            |_| Message::Noop,
        )
        .discard();

        let tx_app_hist = tx_app.clone();
        let history_task = Task::perform(
            async move {
                History::new().run(rx_hist, tx_app_hist).await;
            },
            |_| Message::Noop,
        )
        .discard();

        // Adressleiste und History als dough-Fenster anlegen (dürfen an alle Kanten andocken)
        let create_window_task = Task::perform(
            {
                let tx_dough = tx_dough.clone();
                async move {
                    let all_edges = vec![
                        DockEdge::Top,
                        DockEdge::Bottom,
                        DockEdge::Left,
                        DockEdge::Right,
                    ];
                    let _ = tx_dough
                        .send(BrowserMessage::CreateWindow {
                            window_id: "address-bar".to_string(),
                            title: "Adressleiste".to_string(),
                            allowed_edges: all_edges.clone(),
                            handle_side: HandleSide::Left,
                            width: 320.0,
                            height: 72.0,
                        })
                        .await;
                    let _ = tx_dough
                        .send(BrowserMessage::CreateWindow {
                            window_id: "history".to_string(),
                            title: "History".to_string(),
                            allowed_edges: all_edges,
                            handle_side: HandleSide::Left,
                            width: 320.0,
                            height: 320.0,
                        })
                        .await;
                }
            },
            |_| Message::Noop,
        )
        .discard();

        // Antworten der Module als Message-Stream in die GUI pumpen
        let incoming = ReceiverStream::new(rx_app).filter_map(|msg| {
            match msg {
                BrowserMessage::VdomRendered { content } => Some(Message::VdomRendered(content)),
                BrowserMessage::LoadFinished { url, success } => {
                    Some(Message::LoadFinished { url, success })
                }
                BrowserMessage::WindowsUpdated { windows } => {
                    Some(Message::WindowsUpdated(windows))
                }
                BrowserMessage::HistoryUpdated { entries } => {
                    Some(Message::HistoryUpdated(entries))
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
            windows: Vec::new(),
            history: Vec::new(),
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
                create_window_task,
            ]),
        )
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::UrlInputChanged(value) => {
                self.url_input = value;
                Task::none()
            }
            Message::UrlSubmitted => {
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
                // History-Modul informieren
                let tx = self.tx_hist.clone();
                Task::perform(
                    async move {
                        let _ = tx
                            .send(BrowserMessage::LoadFinished {
                                url,
                                success,
                            })
                            .await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::HistoryUpdated(entries) => {
                self.history = entries;
                Task::none()
            }
            Message::HistoryEntryClicked(url) => {
                self.url_input = url.clone();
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
            Message::WindowsUpdated(windows) => {
                // Während des Drags die lokale (optimistische) Position/Größe nicht überschreiben
                if let Some(drag_id) = self.dragging.as_ref().map(|d| match d {
                    DragMode::Move(id, ..) | DragMode::Resize(id, ..) => id.clone(),
                }) {
                    let local = self
                        .windows
                        .iter()
                        .find(|w| w.id == drag_id)
                        .map(|w| (w.x, w.y, w.width, w.height));
                    self.windows = windows;
                    if let (Some(pos), Some(w)) = (
                        local,
                        self.windows.iter_mut().find(|w| w.id == drag_id),
                    ) {
                        w.x = pos.0;
                        w.y = pos.1;
                        w.width = pos.2;
                        w.height = pos.3;
                    }
                } else {
                    self.windows = windows;
                }
                Task::none()
            }
            Message::StartDrag(id) => {
                if let Some(w) = self.windows.iter().find(|w| w.id == id) {
                    self.dragging = Some(DragMode::Move(
                        id,
                        self.cursor.0 - w.x,
                        self.cursor.1 - w.y,
                    ));
                }
                Task::none()
            }
            Message::StartResize(id) => {
                if let Some(w) = self.windows.iter().find(|w| w.id == id) {
                    self.dragging = Some(DragMode::Resize(
                        id,
                        w.width,
                        w.height,
                        self.cursor.0,
                        self.cursor.1,
                    ));
                }
                Task::none()
            }
            Message::CursorMoved(x, y) => {
                self.cursor = (x, y);
                match &self.dragging {
                    Some(DragMode::Move(id, off_x, off_y)) => {
                        let nx = (x - off_x).max(0.0);
                        let ny = (y - off_y).max(0.0);
                        // Optimistisches lokales Update → flüssiges Ziehen ohne Roundtrip
                        if let Some(w) = self.windows.iter_mut().find(|w| &w.id == id) {
                            w.x = nx;
                            w.y = ny;
                        }
                        // Position an dough melden (Zustand bleibt konsistent)
                        let id = id.clone();
                        let tx = self.tx_dough.clone();
                        return Task::perform(
                            async move {
                                let _ = tx
                                    .send(BrowserMessage::MoveWindow {
                                        window_id: id,
                                        x: nx,
                                        y: ny,
                                    })
                                    .await;
                            },
                            |_| Message::Noop,
                        )
                        .discard();
                    }
                    Some(DragMode::Resize(id, start_w, start_h, start_x, start_y)) => {
                        let nw = (start_w + (x - start_x)).max(100.0);
                        let nh = (start_h + (y - start_y)).max(40.0);
                        if let Some(w) = self.windows.iter_mut().find(|w| &w.id == id) {
                            w.width = nw;
                            w.height = nh;
                        }
                        let id = id.clone();
                        let tx = self.tx_dough.clone();
                        return Task::perform(
                            async move {
                                let _ = tx
                                    .send(BrowserMessage::ResizeWindow {
                                        window_id: id,
                                        width: nw,
                                        height: nh,
                                    })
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
            Message::ReleaseDrag => {
                if let Some(DragMode::Move(id, _, _)) = self.dragging.take() {
                    // Nahe an einer erlaubten Kante losgelassen → andocken
                    if let Some(w) = self.windows.iter().find(|w| w.id == id) {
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
                                        .send(BrowserMessage::DockWindow {
                                            window_id: id,
                                            edge,
                                        })
                                        .await;
                                },
                                |_| Message::Noop,
                            )
                            .discard();
                        }
                    }
                }
                Task::none()
            }
            Message::WindowResized(w, h) => {
                self.window_size = (w, h);
                Task::none()
            }
            Message::Noop => Task::none(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        // Fenster nach Dock-Position aufteilen
        let mut top = row![].spacing(4);
        let mut bottom = row![].spacing(4);
        let mut left = column![].spacing(4);
        let mut right = column![].spacing(4);
        let mut floating: Vec<&WindowState> = Vec::new();
        for w in &self.windows {
            match w.docked {
                Some(DockEdge::Top) => top = top.push(view_window(w, &self.url_input, &self.history)),
                Some(DockEdge::Bottom) => bottom = bottom.push(view_window(w, &self.url_input, &self.history)),
                Some(DockEdge::Left) => left = left.push(view_window(w, &self.url_input, &self.history)),
                Some(DockEdge::Right) => right = right.push(view_window(w, &self.url_input, &self.history)),
                None => floating.push(w),
            }
        }

        // Hauptbereich: Status + ObjectDOM
        let doc_view: Element<'_, Message> = match &self.document {
            Some(doc) => scrollable(view_element(&doc.root)).height(Length::Fill).into(),
            None => scrollable(text("Noch keine Seite geladen."))
                .height(Length::Fill)
                .into(),
        };
        let content_area = column![text(&self.status), doc_view].spacing(10);

        let middle = row![
            left,
            container(content_area).width(Length::Fill),
            right,
        ]
        .spacing(4);

        let base = column![top, middle, bottom].spacing(4).padding(10);

        // Schwebende Fenster als Overlay mit Offset
        let mut layers: Vec<Element<'_, Message>> = vec![base.into()];
        for w in &floating {
            layers.push(
                container(view_window(w, &self.url_input, &self.history))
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
}

/// Rendert ein dough-Fenster: Anfasser (gerastert) oben oder links,
/// darunter der Inhalt. Der Anfasser löst Drag aus.
/// Ein einzelner Raster-Punkt des Anfassers (gezeichnetes Quadrat, font-unabhängig).
fn grip_dot<'a>() -> container::Container<'a, Message> {
    container(text(""))
        .width(Length::Fixed(3.0))
        .height(Length::Fixed(3.0))
        .style(|t: &iced::Theme| container::Style {
            background: Some(iced::Background::Color(t.palette().text)),
            ..container::Style::default()
        })
}

/// Gerasterter Anfasser: Punktraster (oben: 2 Zeilen, links: 2 Spalten).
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

fn view_window<'a>(
    win: &'a WindowState,
    url_input: &'a str,
    history: &'a [HistoryEntry],
) -> Element<'a, Message> {
    // Anfasser: gerasterte Fläche, oben oder links, so groß wie der Inhalt
    let (handle_width, handle_height) = match win.handle_side {
        HandleSide::Top => (Length::Fill, Length::Shrink),
        HandleSide::Left => (Length::Fixed(18.0), Length::Shrink),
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

    // Kopfzeile: Titel links, Schließen-Button (X) rechts oben
    let close_btn = iced::widget::button(text("X").size(12))
        .on_press(Message::CloseWindow(win.id.clone()))
        .padding(2);
    let header = row![
        text(&win.title).size(12),
        iced::widget::horizontal_space(),
        close_btn,
    ]
    .padding(iced::Padding {
        top: 2.0,
        right: 6.0,
        bottom: 2.0,
        left: 6.0,
    });

    let content: Element<'a, Message> = if win.id == "address-bar" {
        row![text_input("URL eingeben...", url_input)
            .on_input(Message::UrlInputChanged)
            .on_submit(Message::UrlSubmitted)
            .size(16)
            .padding(10)]
        .spacing(10)
        .padding(8)
        .into()
    } else if win.id == "history" {
        // History: alle aufgerufenen Seiten, Klick öffnet sie erneut
        let mut list = column![].spacing(2).padding(4);
        if history.is_empty() {
            list = list.push(text("Noch keine Seiten besucht.").size(12));
        }
        for entry in history {
            list = list.push(
                iced::widget::button(text(&entry.url).size(12))
                    .on_press(Message::HistoryEntryClicked(entry.url.clone()))
                    .width(Length::Fill),
            );
        }
        // History-Fenster ist so hoch wie die Liste
        list.into()
    } else {
        container(text(&win.title)).padding(8).into()
    };

    // Resize-Griff rechts unten (skaliert das Fenster)
    let resize_grip = mouse_area(
        container(text(""))
            .width(Length::Fixed(12.0))
            .height(Length::Fixed(12.0))
            .style(|theme: &iced::Theme| container::Style {
                border: Border {
                    color: theme.palette().text,
                    width: 2.0,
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

/// Rendert ein ObjectDOM-Element als Kasten: Rahmen + Padding,
/// innen Tagname, ID und Klasse als Text, Kinder verschachtelt.
fn view_element(el: &DomElement) -> Element<'_, Message> {
    let label = format!("<{} >  id={}  class={:?}", el.kind.tag_name(), el.id, el.kind);
    let mut col = column![text(label)].spacing(4).padding(8);
    for child in &el.children {
        match child {
            DomNode::Element(child_el) => col = col.push(view_element(child_el)),
            DomNode::Text(t) => col = col.push(text(t.trim().to_string())),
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
