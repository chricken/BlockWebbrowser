use serde::{Deserialize, Serialize};

/// Ein Knoten im Virtual DOM – vergleichbar mit React's VNode.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VNode {
    Element(VElement),
    Text(VText),
}

/// Ein HTML-Element im VDOM (z.B. <div>, <p>, <a>)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VElement {
    pub tag: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<VNode>,
}

/// Ein Textknoten im VDOM
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VText {
    pub content: String,
}

impl VElement {
    pub fn new(tag: &str) -> Self {
        Self {
            tag: tag.to_string(),
            attributes: Vec::new(),
            children: Vec::new(),
        }
    }

    /// Rendert den VDOM-Baum als lesbaren Text (für Debug/CLI-Ausgabe)
    pub fn to_debug_string(&self, indent: usize) -> String {
        let pad = "  ".repeat(indent);
        let attrs = self.attributes.iter()
            .map(|(k, v)| format!(" {}=\"{}\"", k, v))
            .collect::<String>();
        let mut result = format!("{}<{}{}>\n", pad, self.tag, attrs);
        for child in &self.children {
            match child {
                VNode::Element(el) => result.push_str(&el.to_debug_string(indent + 1)),
                VNode::Text(txt) => result.push_str(&format!("{}  \"{}\"\n", "  ".repeat(indent + 1), txt.content)),
            }
        }
        result.push_str(&format!("{}</{}>\n", pad, self.tag));
        result
    }
}
