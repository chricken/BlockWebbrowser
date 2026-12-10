use serde::{Deserialize, Serialize};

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
    /// Framer → App: Gerenderter VDOM als Textbaum (für die Anzeige)
    VdomRendered { content: String },
}
