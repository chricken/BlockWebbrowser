pub mod object_dom;
pub mod parser;

pub use object_dom::{DomElement, DomNode, ElementKind, ObjectDocument};
pub use parser::parse_html;

use browser_core::{BrowserMessage, BrowserModule};
use tokio::sync::mpsc;

/// Framer-Modul: empfängt rohes HTML, wandelt es in ein ObjectDOM um,
/// hält den aktuellen Dokument-Zustand und meldet die Baum-Darstellung an die App.
pub struct Framer {
    document: ObjectDocument,
}

impl Framer {
    pub fn new() -> Self {
        Self {
            document: ObjectDocument::new(),
        }
    }
}

impl Default for Framer {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for Framer {
    fn name(&self) -> &'static str {
        "framer"
    }

    async fn run(
        &self,
        mut rx: mpsc::Receiver<BrowserMessage>,
        tx: mpsc::Sender<BrowserMessage>,
    ) {
        // Da run(&self) nutzt, halten wir den Zustand über eine Channel-Schleife
        // mit lokaler Kopie – das ObjectDocument wird bei jedem RenderHtml neu aufgebaut.
        let mut document = self.document.clone();
        while let Some(msg) = rx.recv().await {
            match msg {
                BrowserMessage::RenderHtml { html } => {
                    document = parse_html(&html);
                    let json = serde_json::to_string(&document).unwrap_or_default();
                    let _ = tx
                        .send(BrowserMessage::VdomRendered { content: json })
                        .await;
                    let _ = tx.send(BrowserMessage::VdomUpdated).await;
                }
                // Alle anderen Messages (z. B. LoadFinished) an die App weiterleiten
                other => {
                    let _ = tx.send(other).await;
                }
            }
        }
    }
}
