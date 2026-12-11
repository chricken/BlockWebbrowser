use browser_core::{BrowserMessage, BrowserModule, DockEdge, WindowState};
use tokio::sync::mpsc;

/// dough – Fenstermanager-Modul.
/// Verwaltet schwebende/angedockte Fenster und meldet Zustandsänderungen an die App.
pub struct Dough {
    windows: Vec<WindowState>,
}

impl Dough {
    pub fn new() -> Self {
        Self {
            windows: Vec::new(),
        }
    }

    /// Wendet eine Nachricht auf den Zustand an.
    /// Gibt true zurück, wenn sich etwas geändert hat (dann WindowsUpdated senden).
    fn apply(&mut self, msg: &BrowserMessage) -> bool {
        match msg {
            BrowserMessage::CreateWindow {
                window_id,
                title,
                allowed_edges,
                handle_side,
                width,
                height,
                resize_mode,
                x,
                y,
            } => {
                if self.windows.iter().any(|w| &w.id == window_id) {
                    return false;
                }
                self.windows.push(WindowState {
                    id: window_id.clone(),
                    title: title.clone(),
                    x: *x,
                    y: *y,
                    width: *width,
                    height: *height,
                    resize_mode: *resize_mode,
                    docked: None,
                    allowed_edges: allowed_edges.clone(),
                    handle_side: *handle_side,
                });
                true
            }
            BrowserMessage::ResizeWindow {
                window_id,
                width,
                height,
            } => match self.windows.iter_mut().find(|w| &w.id == window_id) {
                Some(w) => {
                    w.width = (*width).max(100.0);
                    w.height = (*height).max(40.0);
                    true
                }
                None => false,
            },
            BrowserMessage::MoveWindow { window_id, x, y } => {
                match self.windows.iter_mut().find(|w| &w.id == window_id) {
                    Some(w) => {
                        w.x = (*x).max(0.0);
                        w.y = (*y).max(0.0);
                        w.docked = None;
                        true
                    }
                    None => false,
                }
            }
            BrowserMessage::DockWindow { window_id, edge } => {
                match self.windows.iter_mut().find(|w| &w.id == window_id) {
                    Some(w) if w.allowed_edges.contains(edge) => {
                        w.docked = Some(*edge);
                        true
                    }
                    _ => false,
                }
            }
            BrowserMessage::UndockWindow { window_id } => {
                match self.windows.iter_mut().find(|w| &w.id == window_id) {
                    Some(w) if w.docked.is_some() => {
                        w.docked = None;
                        true
                    }
                    _ => false,
                }
            }
            BrowserMessage::FocusWindow { window_id } => {
                // Fenster ans Ende der Liste = Vordergrund (wird zuletzt gerendert)
                match self.windows.iter().position(|w| &w.id == window_id) {
                    Some(pos) => {
                        let w = self.windows.remove(pos);
                        self.windows.push(w);
                        true
                    }
                    None => false,
                }
            }
            BrowserMessage::RestoreWindows { windows } => {
                // leere Liste ignorieren (z. B. erste Sitzung ohne gespeicherten Zustand)
                if windows.is_empty() {
                    return false;
                }
                self.windows = windows.clone();
                true
            }
            BrowserMessage::CloseWindow { window_id } => {
                let before = self.windows.len();
                self.windows.retain(|w| &w.id != window_id);
                self.windows.len() != before
            }
            _ => false,
        }
    }
}

impl Default for Dough {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for Dough {
    fn name(&self) -> &'static str {
        "dough"
    }

    async fn run(
        &self,
        mut rx: mpsc::Receiver<BrowserMessage>,
        tx: mpsc::Sender<BrowserMessage>,
    ) {
        let mut dough = Dough::new();
        while let Some(msg) = rx.recv().await {
            if dough.apply(&msg) {
                let _ = tx
                    .send(BrowserMessage::WindowsUpdated {
                        windows: dough.windows.clone(),
                    })
                    .await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use browser_core::HandleSide;

    fn create_msg() -> BrowserMessage {
        BrowserMessage::CreateWindow {
            window_id: "address-bar".to_string(),
            title: "Adressleiste".to_string(),
            allowed_edges: vec![DockEdge::Top, DockEdge::Left],
            handle_side: HandleSide::Top,
            width: 320.0,
            height: 120.0,
            resize_mode: browser_core::ResizeMode::Both,
            x: 60.0,
            y: 60.0,
        }
    }

    #[test]
    fn create_window_and_broadcast_state() {
        let mut dough = Dough::new();
        assert!(dough.apply(&create_msg()));
        // doppelt anlegen geht nicht
        assert!(!dough.apply(&create_msg()));
        assert_eq!(dough.windows.len(), 1);
        assert_eq!(dough.windows[0].id, "address-bar");
        assert_eq!(dough.windows[0].docked, None);
    }

    #[test]
    fn dock_only_on_allowed_edges() {
        let mut dough = Dough::new();
        dough.apply(&create_msg());
        // Top ist erlaubt
        assert!(dough.apply(&BrowserMessage::DockWindow {
            window_id: "address-bar".to_string(),
            edge: DockEdge::Top,
        }));
        assert_eq!(dough.windows[0].docked, Some(DockEdge::Top));
        // Right ist nicht erlaubt
        assert!(!dough.apply(&BrowserMessage::DockWindow {
            window_id: "address-bar".to_string(),
            edge: DockEdge::Right,
        }));
        assert_eq!(dough.windows[0].docked, Some(DockEdge::Top));
        // Verschieben löst das Dock
        assert!(dough.apply(&BrowserMessage::MoveWindow {
            window_id: "address-bar".to_string(),
            x: 100.0,
            y: 120.0,
        }));
        assert_eq!(dough.windows[0].docked, None);
        assert_eq!(dough.windows[0].x, 100.0);
        assert_eq!(dough.windows[0].y, 120.0);
    }

    #[test]
    fn close_window_removes_it() {
        let mut dough = Dough::new();
        dough.apply(&create_msg());
        assert!(dough.apply(&BrowserMessage::CloseWindow {
            window_id: "address-bar".to_string(),
        }));
        assert!(dough.windows.is_empty());
    }
}
