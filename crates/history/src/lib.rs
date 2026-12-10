use browser_core::{BrowserMessage, BrowserModule, HistoryEntry};
use tokio::sync::mpsc;

/// History-Modul: merkt sich alle erfolgreich aufgerufenen Webseiten
/// (neueste zuerst) und meldet Änderungen an die App.
pub struct History {
    entries: Vec<HistoryEntry>,
}

impl History {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Wendet eine Nachricht an. Gibt true zurück, wenn sich die History geändert hat.
    fn apply(&mut self, msg: &BrowserMessage) -> bool {
        match msg {
            BrowserMessage::LoadFinished { url, success: true } => {
                let visited_at = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                // Duplikate vermeiden: vorhandene URL nach vorne schieben
                self.entries.retain(|e| &e.url != url);
                self.entries.insert(
                    0,
                    HistoryEntry {
                        url: url.clone(),
                        visited_at,
                    },
                );
                true
            }
            _ => false,
        }
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for History {
    fn name(&self) -> &'static str {
        "history"
    }

    async fn run(
        &self,
        mut rx: mpsc::Receiver<BrowserMessage>,
        tx: mpsc::Sender<BrowserMessage>,
    ) {
        let mut history = History::new();
        while let Some(msg) = rx.recv().await {
            if history.apply(&msg) {
                let _ = tx
                    .send(BrowserMessage::HistoryUpdated {
                        entries: history.entries.clone(),
                    })
                    .await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_successful_loads_newest_first() {
        let mut h = History::new();
        assert!(h.apply(&BrowserMessage::LoadFinished {
            url: "http://a.example".to_string(),
            success: true,
        }));
        assert!(h.apply(&BrowserMessage::LoadFinished {
            url: "http://b.example".to_string(),
            success: true,
        }));
        // Fehler wird nicht aufgenommen
        assert!(!h.apply(&BrowserMessage::LoadFinished {
            url: "http://kaputt.example".to_string(),
            success: false,
        }));
        assert_eq!(h.entries.len(), 2);
        assert_eq!(h.entries[0].url, "http://b.example");
        assert_eq!(h.entries[1].url, "http://a.example");
    }

    #[test]
    fn duplicate_url_moves_to_front() {
        let mut h = History::new();
        h.apply(&BrowserMessage::LoadFinished {
            url: "http://a.example".to_string(),
            success: true,
        });
        h.apply(&BrowserMessage::LoadFinished {
            url: "http://b.example".to_string(),
            success: true,
        });
        h.apply(&BrowserMessage::LoadFinished {
            url: "http://a.example".to_string(),
            success: true,
        });
        assert_eq!(h.entries.len(), 2);
        assert_eq!(h.entries[0].url, "http://a.example");
    }
}
