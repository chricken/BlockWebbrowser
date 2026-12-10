use crate::vdom::{VElement, VNode, VText};
use html5ever::parse_document;
use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};

/// Parst HTML-String in einen Virtual DOM (VNode-Baum).
pub fn parse_html(html: &str) -> VNode {
    let dom = parse_document(RcDom::default(), Default::default())
        .from_utf8()
        .read_from(&mut html.as_bytes())
        .unwrap();

    convert_node(&dom.document)
}

fn convert_node(handle: &Handle) -> VNode {
    let node = handle;
    match &node.data {
        NodeData::Document => {
            // Document-Wurzel: Kinder zusammenführen
            let children: Vec<VNode> = node.children.borrow().iter().map(convert_node).collect();
            VNode::Element(VElement {
                tag: "#document".to_string(),
                attributes: Vec::new(),
                children,
            })
        }
        NodeData::Element { name, attrs, .. } => {
            let tag = name.local.to_string();
            let attributes: Vec<(String, String)> = attrs.borrow().iter()
                .map(|a| (a.name.local.to_string(), a.value.to_string()))
                .collect();
            let children: Vec<VNode> = node.children.borrow().iter().map(convert_node).collect();
            VNode::Element(VElement { tag, attributes, children })
        }
        NodeData::Text { contents } => {
            VNode::Text(VText {
                content: contents.borrow().to_string(),
            })
        }
        _ => VNode::Text(VText { content: String::new() }),
    }
}
