use serde::{Deserialize, Serialize};

/// Unterstützte Element-Typen – jedes Element ist ein solches Objekt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ElementKind {
    /// Wurzel des ObjectDocument (intern, kein HTML-Tag)
    Root,
    Head,
    Body,
    Title,
    Div,
    P,
    Header,
    Footer,
    Main,
    Nav,
}

impl ElementKind {
    /// Liefert den Element-Typ für unterstützte Tags, sonst None (Tag wird ignoriert).
    pub fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "head" => Some(ElementKind::Head),
            "body" => Some(ElementKind::Body),
            "title" => Some(ElementKind::Title),
            "div" => Some(ElementKind::Div),
            "p" => Some(ElementKind::P),
            "header" => Some(ElementKind::Header),
            "footer" => Some(ElementKind::Footer),
            "main" => Some(ElementKind::Main),
            "nav" => Some(ElementKind::Nav),
            _ => None,
        }
    }

    pub fn tag_name(&self) -> String {
        match self {
            ElementKind::Root => "#document".to_string(),
            ElementKind::Head => "head".to_string(),
            ElementKind::Body => "body".to_string(),
            ElementKind::Title => "title".to_string(),
            ElementKind::Div => "div".to_string(),
            ElementKind::P => "p".to_string(),
            ElementKind::Header => "header".to_string(),
            ElementKind::Footer => "footer".to_string(),
            ElementKind::Main => "main".to_string(),
            ElementKind::Nav => "nav".to_string(),
        }
    }
}

/// Ein Knoten im ObjectDOM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DomNode {
    Element(DomElement),
    Text(String),
}

/// Ein Element-Objekt im ObjectDOM: einmalige ID, Typ, Attribute, Kinder.
/// Die ID stammt aus dem HTML-id-Attribut oder wird als "blck_N" generiert.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomElement {
    pub id: String,
    pub kind: ElementKind,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<DomNode>,
}

/// Das Object Document – Wurzelobjekt, in dem alle darzustellenden
/// Elemente hinterlegt sind.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectDocument {
    pub root: DomElement,
    next_id: u64,
}

impl ObjectDocument {
    pub fn new() -> Self {
        Self {
            root: DomElement {
                id: "blck_0".to_string(),
                kind: ElementKind::Root,
                attributes: Vec::new(),
                children: Vec::new(),
            },
            next_id: 1,
        }
    }

    /// Hängt ein Kind an ein Element an. Fehlt die ID (kein id-Attribut),
    /// wird eine neue mit "blck_"-Präfix vergeben. Gibt die ID zurück.
    pub fn append_child(&mut self, parent_id: &str, node: DomNode) -> String {
        let node = match node {
            DomNode::Element(mut el) => {
                if el.id.is_empty() {
                    el.id = format!("blck_{}", self.next_id);
                    self.next_id += 1;
                }
                DomNode::Element(el)
            }
            other => other,
        };
        let id = match &node {
            DomNode::Element(el) => el.id.clone(),
            _ => String::new(),
        };
        append_to(&mut self.root, parent_id, node);
        id
    }

    /// Rendert den ObjectDOM als Baum (├── └──) für die Anzeige.
    pub fn to_tree_string(&self) -> String {
        let mut out = String::new();
        render_node(&DomNode::Element(self.root.clone()), "", true, &mut out);
        out
    }
}

impl Default for ObjectDocument {
    fn default() -> Self {
        Self::new()
    }
}

fn append_to(element: &mut DomElement, target_id: &str, node: DomNode) {
    if element.id == target_id {
        element.children.push(node);
        return;
    }
    for child in &mut element.children {
        if let DomNode::Element(el) = child {
            append_to(el, target_id, node.clone());
        }
    }
}

fn render_node(node: &DomNode, prefix: &str, is_last: bool, out: &mut String) {
    let connector = if is_last { "└── " } else { "├── " };
    match node {
        DomNode::Element(el) => {
            let attrs = el.attributes.iter()
                .map(|(k, v)| format!(" {}=\"{}\"", k, v))
                .collect::<String>();
            out.push_str(&format!("{}{}[{}] <{}>{}\n", prefix, connector, el.id, el.kind.tag_name(), attrs));
            let child_prefix = format!("{}{}", prefix, if is_last { "    " } else { "│   " });
            let count = el.children.len();
            for (i, child) in el.children.iter().enumerate() {
                render_node(child, &child_prefix, i == count - 1, out);
            }
        }
        DomNode::Text(t) => {
            let trimmed = t.trim();
            if !trimmed.is_empty() {
                out.push_str(&format!("{}{}\"{}\"\n", prefix, connector, trimmed));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn element_kinds_from_tags() {
        assert_eq!(ElementKind::from_tag("div"), Some(ElementKind::Div));
        assert_eq!(ElementKind::from_tag("nav"), Some(ElementKind::Nav));
        assert_eq!(ElementKind::from_tag("span"), None);
        assert_eq!(ElementKind::from_tag("a"), None);
    }

    #[test]
    fn document_assigns_unique_ids_and_renders_tree() {
        let mut doc = ObjectDocument::new();
        let body_id = doc.append_child("blck_0", DomNode::Element(DomElement {
            id: String::new(),
            kind: ElementKind::Body,
            attributes: vec![],
            children: vec![],
        }));
        let p_id = doc.append_child(&body_id, DomNode::Element(DomElement {
            id: "mein-p".to_string(),
            kind: ElementKind::P,
            attributes: vec![],
            children: vec![DomNode::Text("Hallo".to_string())],
        }));
        assert_eq!(body_id, "blck_1");
        assert_eq!(p_id, "mein-p");
        let tree = doc.to_tree_string();
        assert!(tree.contains("<body>"), "{}", tree);
        assert!(tree.contains("[mein-p] <p>"), "{}", tree);
        assert!(tree.contains("└── \"Hallo\""), "{}", tree);
    }
}
