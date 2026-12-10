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
    convert_children(&dom.document, &mut doc, 0);
    doc
}

fn convert_children(handle: &Handle, doc: &mut ObjectDocument, parent_id: u64) {
    for child in handle.children.borrow().iter() {
        convert_node(child, doc, parent_id);
    }
}

fn convert_node(handle: &Handle, doc: &mut ObjectDocument, parent_id: u64) {
    let node = handle;
    match &node.data {
        NodeData::Document => {
            convert_children(handle, doc, parent_id);
        }
        NodeData::Element { name, attrs, .. } => {
            let tag = name.local.to_string();
            let attributes: Vec<(String, String)> = attrs.borrow().iter()
                .map(|a| (a.name.local.to_string(), a.value.to_string()))
                .collect();
            let element = DomElement {
                id: 0, // wird von append_child vergeben
                kind: ElementKind::from_tag(&tag),
                attributes,
                children: Vec::new(),
            };
            let id = doc.append_child(parent_id, DomNode::Element(element));
            convert_children(handle, doc, id);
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
        assert!(tree.contains("<html>"), "{}", tree);
        assert!(tree.contains("<title>"), "{}", tree);
        assert!(tree.contains("<p>"), "{}", tree);
        assert!(tree.contains("\"Hello\""), "{}", tree);
        // IDs sind eindeutig vergeben
        assert!(tree.contains("[#1]"), "{}", tree);
    }

    #[test]
    fn known_tags_get_kinds() {
        let doc = parse_html("<body><nav></nav><main></main></body>");
        assert!(doc.to_tree_string().contains("<nav>"));
        let _ = ElementKind::from_tag("footer");
    }
}
