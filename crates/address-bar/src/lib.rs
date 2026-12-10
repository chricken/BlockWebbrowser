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
                    let url = normalize_url(&url);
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

/// Fügt `http://` voran, wenn kein Protokoll angegeben wurde.
fn normalize_url(url: &str) -> String {
    let url = url.trim();
    if url.contains("://") {
        url.to_string()
    } else {
        format!("http://{}", url)
    }
}

#[cfg(test)]
mod tests {
    use super::normalize_url;

    #[test]
    fn adds_http_when_missing() {
        assert_eq!(normalize_url("example.com"), "http://example.com");
        assert_eq!(normalize_url("  example.com/path "), "http://example.com/path");
    }

    #[test]
    fn keeps_existing_protocol() {
        assert_eq!(normalize_url("https://example.com"), "https://example.com");
        assert_eq!(normalize_url("http://example.com"), "http://example.com");
    }
}
