pub mod vdom;
pub mod parser;

pub use vdom::{VNode, VElement, VText};
pub use parser::parse_html;

use browser_core::{BrowserMessage, BrowserModule};
use tokio::sync::mpsc;

/// Framer-Modul: empfängt rohes HTML, wandelt es in einen Virtual DOM um
/// und meldet das gerenderte Ergebnis an die App.
pub struct Framer;

impl BrowserModule for Framer {
    fn name(&self) -> &'static str {
        "framer"
    }

    async fn run(
        &self,
        mut rx: mpsc::Receiver<BrowserMessage>,
        tx: mpsc::Sender<BrowserMessage>,
    ) {
        while let Some(msg) = rx.recv().await {
            match msg {
                BrowserMessage::RenderHtml { html } => {
                    let vnode = parse_html(&html);
                    let content = match &vnode {
                        VNode::Element(el) => el.to_debug_string(0),
                        VNode::Text(t) => t.content.clone(),
                    };
                    let _ = tx
                        .send(BrowserMessage::VdomRendered { content })
                        .await;
                    let _ = tx.send(BrowserMessage::VdomUpdated).await;
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_render_simple_html() {
        let vnode = parse_html("<html><body><p>Hello</p></body></html>");
        if let VNode::Element(el) = vnode {
            let out = el.to_debug_string(0);
            assert!(out.contains("<p>"), "VDOM enthält <p>: {}", out);
            assert!(out.contains("Hello"), "VDOM enthält Text: {}", out);
        } else {
            panic!("Erwartet Element-Knoten");
        }
    }
}
