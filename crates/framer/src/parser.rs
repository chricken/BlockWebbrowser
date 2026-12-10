use crate::object_dom::{DomElement, DomNode, ElementKind, ObjectDocument};
use html5ever::parse_document;
use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};

/// Parst einen HTML-String in ein ObjectDocument (ObjectDOM mit IDs).
pub fn parse_html(html: &str) -> ObjectDocument {
    let dom = parse_document(RcDom::default(), Default::default())
        .from_utf8()
        .read_from(&mut html.as_bytes())
        .unwrap();

    let mut doc = ObjectDocument::new();
    convert_children(&dom.document, &mut doc, "blck_0");
    doc
}

fn convert_children(handle: &Handle, doc: &mut ObjectDocument, parent_id: &str) {
    for child in handle.children.borrow().iter() {
        convert_node(child, doc, parent_id);
    }
}

fn convert_node(handle: &Handle, doc: &mut ObjectDocument, parent_id: &str) {
    let node = handle;
    match &node.data {
        NodeData::Document => {
            convert_children(handle, doc, parent_id);
        }
        NodeData::Element { name, attrs, .. } => {
            let tag = name.local.to_string();
            match ElementKind::from_tag(&tag) {
                Some(kind) => {
                    let attributes: Vec<(String, String)> = attrs.borrow().iter()
                        .map(|a| (a.name.local.to_string(), a.value.to_string()))
                        .collect();
                    // ID aus dem id-Attribut übernehmen, sonst leer (wird zu blck_N)
                    let id = attributes.iter()
                        .find(|(k, _)| k == "id")
                        .map(|(_, v)| v.clone())
                        .unwrap_or_default();
                    let element = DomElement {
                        id,
                        kind,
                        attributes,
                        children: Vec::new(),
                    };
                    let id = doc.append_child(parent_id, DomNode::Element(element));
                    convert_children(handle, doc, &id);
                }
                // Nicht unterstützte Tags ignorieren: Kinder rutschen an den Parent
                None => convert_children(handle, doc, parent_id),
            }
        }
        NodeData::Text { contents } => {
            let text = contents.borrow().to_string();
            if !text.trim().is_empty() {
                doc.append_child(parent_id, DomNode::Text(text));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object_dom::ElementKind;

    #[test]
    fn parses_html_into_object_dom() {
        let doc = parse_html("<html><head><title>T</title></head><body><p>Hello</p></body></html>");
        let tree = doc.to_tree_string();
        // <html> ist nicht unterstützt und wird ignoriert, head/body rutschen hoch
        assert!(!tree.contains("<html>"), "{}", tree);
        assert!(tree.contains("<head>"), "{}", tree);
        assert!(tree.contains("<title>"), "{}", tree);
        assert!(tree.contains("<p>"), "{}", tree);
        assert!(tree.contains("\"Hello\""), "{}", tree);
        // IDs werden als blck_N vergeben
        assert!(tree.contains("[blck_1]"), "{}", tree);
    }

    #[test]
    fn id_comes_from_id_attribute() {
        let doc = parse_html("<body><div id=\"main\"><p>Hi</p></div><p>Zwei</p></body>");
        let tree = doc.to_tree_string();
        assert!(tree.contains("[main] <div>"), "{}", tree);
        // das <p> ohne id-Attribut bekommt eine blck_-ID
        assert!(tree.contains("[blck_"), "{}", tree);
    }

    #[test]
    fn known_tags_get_kinds() {
        let doc = parse_html("<body><nav></nav><main></main></body>");
        assert!(doc.to_tree_string().contains("<nav>"));
        assert!(ElementKind::from_tag("footer").is_some());
    }

    #[test]
    fn unsupported_tags_are_ignored_but_children_kept() {
        let doc = parse_html("<body><span><p>Text</p></span></body>");
        let tree = doc.to_tree_string();
        assert!(!tree.contains("<span>"), "{}", tree);
        assert!(tree.contains("<p>"), "{}", tree);
        assert!(tree.contains("\"Text\""), "{}", tree);
    }
}
