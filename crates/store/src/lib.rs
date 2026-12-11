use browser_core::{BrowserMessage, BrowserModule, PersistedState};
use std::path::PathBuf;
use tokio::sync::mpsc;

/// store-Modul: persistiert Einstellungen, Fensterzustände und History
/// in einer JSON-Datei und stellt sie beim Start wieder her.
pub struct Store {
    file: PathBuf,
    state: PersistedState,
}

const STORE_FILE: &str = "block-webbrowser.json";

impl Store {
    pub fn new() -> Self {
        let file = PathBuf::from(STORE_FILE);
        let state = std::fs::read_to_string(&file)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Self { file, state }
    }

    fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.state) {
            let _ = std::fs::write(&self.file, json);
        }
    }

    fn apply(&mut self, msg: &BrowserMessage) {
        match msg {
            BrowserMessage::PersistSettings { key, value } => {
                self.state.settings.insert(key.clone(), value.clone());
                self.save();
            }
            BrowserMessage::PersistWindows { windows } => {
                self.state.windows = windows.clone();
                self.save();
            }
            BrowserMessage::PersistHistory { entries } => {
                self.state.history = entries.clone();
                self.save();
            }
            _ => {}
        }
    }
}

impl Default for Store {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for Store {
    fn name(&self) -> &'static str {
        "store"
    }

    async fn run(
        &self,
        mut rx: mpsc::Receiver<BrowserMessage>,
        tx: mpsc::Sender<BrowserMessage>,
    ) {
        let mut store = Store::new();
        // beim Start gespeicherten Zustand an die App melden
        let _ = tx
            .send(BrowserMessage::PersistedStateLoaded {
                state: store.state.clone(),
            })
            .await;
        while let Some(msg) = rx.recv().await {
            store.apply(&msg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persist_and_reload() {
        let dir = std::env::temp_dir().join(format!("store-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("test.json");
        let mut s = Store {
            file: file.clone(),
            state: PersistedState::default(),
        };
        s.apply(&BrowserMessage::PersistSettings {
            key: "primary_color".to_string(),
            value: serde_json::json!([255, 0, 0]),
        });
        s.apply(&BrowserMessage::PersistHistory {
            entries: vec![browser_core::HistoryEntry {
                url: "http://a.example".to_string(),
                visited_at: 1,
            }],
        });
        // neu laden
        let s2 = Store { file, state: PersistedState::default() };
        let loaded: PersistedState =
            serde_json::from_str(&std::fs::read_to_string(&s2.file).unwrap()).unwrap();
        assert_eq!(loaded.settings["primary_color"], serde_json::json!([255, 0, 0]));
        assert_eq!(loaded.history.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
