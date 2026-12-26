use crate::model::{Document, Formatted, Node, Origin};

pub(crate) fn document(document: Document) -> Formatted {
    let mut text = String::new();
    let mut origins = Vec::new();
    for node in document.nodes {
        match node {
            Node::Text { text: run, start } => {
                origins.push(Origin {
                    offset: text.len(),
                    position: start,
                });
                text.push_str(&run);
            }
        }
    }
    Formatted { text, origins }
}
