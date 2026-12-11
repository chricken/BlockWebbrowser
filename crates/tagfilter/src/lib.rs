use browser_core::{BrowserMessage, BrowserModule, ViewMode, ALL_VIEW_MODES};
use std::collections::HashMap;
use tokio::sync::mpsc;

/// Thematisch sortierte HTML-Tag-Gruppen.
pub const TAG_GROUPS: &[(&str, &[&str])] = &[
    ("Struktur", &["html", "head", "body", "header", "footer", "main", "nav", "aside", "section", "article", "div"]),
    ("Text", &["title", "p", "h1", "h2", "h3", "h4", "h5", "h6", "span", "a", "strong", "em", "ul", "ol", "li", "blockquote", "pre", "code"]),
    ("Medien", &["img", "video", "audio", "figure", "figcaption", "svg", "canvas"]),
    ("Formulare", &["form", "input", "button", "label", "select", "option", "textarea"]),
    ("Tabellen", &["table", "thead", "tbody", "tr", "td", "th"]),
    ("Sonstiges", &["script", "style", "link", "meta", "br", "hr"]),
];

/// tagfilter-Modul: verwaltet pro Tag und Ansicht, ob das Tag dargestellt wird.
/// Default: alles sichtbar.
pub struct TagFilter {
    /// tag → [sichtbar je Ansicht (Outline, Tree, Graph, Webpage)]
    visibility: HashMap<String, [bool; 4]>,
}

impl TagFilter {
    pub fn new() -> Self {
        Self {
            visibility: HashMap::new(),
        }
    }

    pub fn is_visible(&self, tag: &str, view: ViewMode) -> bool {
        self.visibility
            .get(tag)
            .map(|v| v[view.index()])
            .unwrap_or(true)
    }

    fn apply(&mut self, msg: &BrowserMessage) -> Vec<BrowserMessage> {
        let mut out = Vec::new();
        match msg {
            BrowserMessage::SetTagVisible {
                tag,
                view,
                visible,
            } => {
                let entry = self.visibility.entry(tag.clone()).or_insert([true; 4]);
                entry[view.index()] = *visible;
                out.push(BrowserMessage::TagVisibilityChanged {
                    tag: tag.clone(),
                    view: *view,
                    visible: *visible,
                });
            }
            BrowserMessage::SetGroupVisible {
                group,
                view,
                visible,
            } => {
                if let Some((_, tags)) = TAG_GROUPS.iter().find(|(g, _)| g == group) {
                    for tag in *tags {
                        let entry = self.visibility.entry(tag.to_string()).or_insert([true; 4]);
                        entry[view.index()] = *visible;
                        out.push(BrowserMessage::TagVisibilityChanged {
                            tag: tag.to_string(),
                            view: *view,
                            visible: *visible,
                        });
                    }
                }
            }
            _ => {}
        }
        out
    }
}

impl Default for TagFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for TagFilter {
    fn name(&self) -> &'static str {
        "tagfilter"
    }

    async fn run(
        &self,
        mut rx: mpsc::Receiver<BrowserMessage>,
        tx: mpsc::Sender<BrowserMessage>,
    ) {
        let mut filter = TagFilter::new();
        let _ = tx
            .send(BrowserMessage::RegisterModule {
                name: "Tag-Filter".to_string(),
            })
            .await;
        while let Some(msg) = rx.recv().await {
            for changed in filter.apply(&msg) {
                let _ = tx.send(changed).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_visibility_per_view() {
        let mut f = TagFilter::new();
        assert!(f.is_visible("div", ViewMode::Outline));
        let out = f.apply(&BrowserMessage::SetTagVisible {
            tag: "div".to_string(),
            view: ViewMode::Graph,
            visible: false,
        });
        assert_eq!(out.len(), 1);
        assert!(!f.is_visible("div", ViewMode::Graph));
        assert!(f.is_visible("div", ViewMode::Outline));
    }

    #[test]
    fn group_toggle_sets_all_members() {
        let mut f = TagFilter::new();
        let out = f.apply(&BrowserMessage::SetGroupVisible {
            group: "Text".to_string(),
            view: ViewMode::Tree,
            visible: false,
        });
        assert!(out.len() >= 5);
        for (_, tags) in TAG_GROUPS.iter().find(|(g, _)| *g == "Text").into_iter() {
            for t in *tags {
                assert!(!f.is_visible(t, ViewMode::Tree), "{}", t);
            }
        }
        // andere Ansicht unangetastet
        assert!(f.is_visible("p", ViewMode::Outline));
        let _ = ALL_VIEW_MODES;
    }
}
