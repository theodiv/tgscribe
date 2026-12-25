use crate::model::{Document, Formatted, Node};

pub(crate) fn document(document: Document) -> Formatted {
    let text = document
        .nodes
        .into_iter()
        .map(|node| match node {
            Node::Text(run) => run,
        })
        .collect();
    Formatted { text }
}
