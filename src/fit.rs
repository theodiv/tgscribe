use crate::model::canonical::Canonical;

pub(crate) fn split(text: Canonical) -> Vec<Canonical> {
    // The server refuses an empty text, so it makes no message.
    if text.is_empty() {
        Vec::new()
    } else {
        vec![text]
    }
}
