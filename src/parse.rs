use crate::model::{Document, Node, Position};

pub(crate) fn plain(text: &str) -> Document {
    // A line ending reads as CommonMark and HTML read one, so every source
    // counts the lines of its input alike.
    let mut run = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((line, after)) = rest.split_once('\r') {
        run.push_str(line);
        run.push('\n');
        rest = after.strip_prefix('\n').unwrap_or(after);
    }
    run.push_str(rest);

    Document {
        nodes: vec![Node::Text {
            text: run,
            start: Position::START,
        }],
    }
}
