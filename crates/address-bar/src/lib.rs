pub mod http;

pub use http::fetch_url;

use browser_core::{BrowserMessage, BrowserModule};
use tokio::sync::mpsc;

/// Adressleisten-Modul: nimmt URLs entgegen, lädt den Inhalt per HTTP
/// und leitet das rohe HTML an den Framer weiter.
pub struct AddressBar;

impl BrowserModule for AddressBar {
    fn name(&self) -> &'static str {
        "address-bar"
    }

    async fn run(
        &self,
        mut rx: mpsc::Receiver<BrowserMessage>,
        tx: mpsc::Sender<BrowserMessage>,
    ) {
        while let Some(msg) = rx.recv().await {
            match msg {
                BrowserMessage::Navigate { url } => {
                    match fetch_url(&url).await {
                        Ok(html) => {
                            let _ = tx.send(BrowserMessage::RenderHtml { html }).await;
                            let _ = tx
                                .send(BrowserMessage::LoadFinished {
                                    url,
                                    success: true,
                                })
                                .await;
                        }
                        Err(_) => {
                            let _ = tx
                                .send(BrowserMessage::LoadFinished {
                                    url,
                                    success: false,
                                })
                                .await;
                        }
                    }
                }
                _ => {}
            }
        }
    }
}
