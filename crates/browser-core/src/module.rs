use tokio::sync::mpsc;
use crate::message::BrowserMessage;

/// Standard-Schnittstelle für jedes Browser-Modul.
/// Jedes Modul läuft in einem eigenen tokio-Task und empfängt Messages über einen Channel.
#[allow(async_fn_in_trait)]
pub trait BrowserModule: Send + 'static {
    /// Name des Moduls (für Logging/Debugging)
    fn name(&self) -> &'static str;

    /// Startet das Modul. Bekommt einen Receiver für eingehende Messages
    /// und einen Sender, um Messages an andere Module zu senden.
    async fn run(
        &self,
        rx: mpsc::Receiver<BrowserMessage>,
        tx: mpsc::Sender<BrowserMessage>,
    );
}
