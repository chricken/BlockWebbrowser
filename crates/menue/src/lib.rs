use browser_core::{BrowserMessage, BrowserModule};
use tokio::sync::mpsc;

/// menue-Modul: hält, welches Menü-Panel geöffnet ist ("Fenster", "Ansicht"),
/// und meldet Änderungen an die App.
pub struct Menue {
    open_panel: Option<String>,
}

impl Menue {
    pub fn new() -> Self {
        Self { open_panel: None }
    }

    fn apply(&mut self, msg: &BrowserMessage) -> Option<BrowserMessage> {
        match msg {
            BrowserMessage::ToggleMenuPanel { panel } => {
                // erneutes Antippen desselben Panels klappt zu
                self.open_panel = if self.open_panel == *panel { None } else { panel.clone() };
                Some(BrowserMessage::MenuPanelChanged {
                    panel: self.open_panel.clone(),
                })
            }
            _ => None,
        }
    }
}

impl Default for Menue {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for Menue {
    fn name(&self) -> &'static str {
        "menue"
    }

    async fn run(
        &self,
        mut rx: mpsc::Receiver<BrowserMessage>,
        tx: mpsc::Sender<BrowserMessage>,
    ) {
        let mut menue = Menue::new();
        let _ = tx
            .send(BrowserMessage::RegisterModule {
                name: "Menü".to_string(),
            })
            .await;
        while let Some(msg) = rx.recv().await {
            if let Some(changed) = menue.apply(&msg) {
                let _ = tx.send(changed).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_panel_open_close() {
        let mut m = Menue::new();
        let out = m.apply(&BrowserMessage::ToggleMenuPanel {
            panel: Some("Fenster".to_string()),
        });
        assert!(matches!(
            out,
            Some(BrowserMessage::MenuPanelChanged {
                panel: Some(_)
            })
        ));
        // nochmal derselbe Panel → zu
        let out = m.apply(&BrowserMessage::ToggleMenuPanel {
            panel: Some("Fenster".to_string()),
        });
        assert!(matches!(
            out,
            Some(BrowserMessage::MenuPanelChanged { panel: None })
        ));
    }
}
