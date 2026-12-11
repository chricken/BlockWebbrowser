use browser_core::{BrowserMessage, BrowserModule, ViewMode};
use tokio::sync::mpsc;

/// ansicht-Modul: hält den aktuellen Ansichtsmodus und die
/// Inhalts-Sichtbarkeit, und meldet Änderungen an die App.
pub struct Ansicht {
    mode: ViewMode,
    show_content: bool,
}

impl Ansicht {
    pub fn new() -> Self {
        Self {
            mode: ViewMode::Outline,
            show_content: true,
        }
    }

    fn apply(&mut self, msg: &BrowserMessage) -> Option<BrowserMessage> {
        match msg {
            BrowserMessage::SetViewMode { mode } => {
                self.mode = *mode;
                Some(BrowserMessage::ViewModeChanged { mode: *mode })
            }
            BrowserMessage::SetShowContent { show } => {
                self.show_content = *show;
                Some(BrowserMessage::ContentVisibilityChanged { show: *show })
            }
            _ => None,
        }
    }
}

impl Default for Ansicht {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for Ansicht {
    fn name(&self) -> &'static str {
        "ansicht"
    }

    async fn run(
        &self,
        mut rx: mpsc::Receiver<BrowserMessage>,
        tx: mpsc::Sender<BrowserMessage>,
    ) {
        let mut state = Ansicht::new();
        // Modul beim Start registrieren (erscheint im Fenster-Menü)
        let _ = tx
            .send(BrowserMessage::RegisterModule {
                name: "Ansicht".to_string(),
            })
            .await;
        while let Some(msg) = rx.recv().await {
            if let Some(changed) = state.apply(&msg) {
                let _ = tx.send(changed).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_mode_changes_broadcast() {
        let mut a = Ansicht::new();
        let out = a.apply(&BrowserMessage::SetViewMode {
            mode: ViewMode::Tree,
        });
        assert!(matches!(
            out,
            Some(BrowserMessage::ViewModeChanged {
                mode: ViewMode::Tree
            })
        ));
        let out = a.apply(&BrowserMessage::SetShowContent { show: false });
        assert!(matches!(
            out,
            Some(BrowserMessage::ContentVisibilityChanged { show: false })
        ));
    }
}
