use crate::model::{Document, Node};

pub(crate) fn plain(text: &str) -> Document {
    Document {
        nodes: vec![Node::Text(text.to_owned())],
    }
}
