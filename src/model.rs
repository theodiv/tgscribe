pub(crate) mod canonical;

pub(crate) struct Document {
    pub(crate) nodes: Vec<Node>,
}

pub(crate) enum Node {
    Text(String),
}

pub(crate) struct Formatted {
    pub(crate) text: String,
}
