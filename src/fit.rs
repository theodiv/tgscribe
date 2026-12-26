use crate::model::canonical::Canonical;
use crate::model::{Change, Code, Diagnostic};

pub(crate) fn split(text: Canonical) -> (Vec<Canonical>, Option<Diagnostic>) {
    if text.is_empty() {
        (Vec::new(), None)
    } else if text.is_blank() {
        let diagnostic = Diagnostic::new(Code::BlankText, Change::Unsent, text.start());
        (Vec::new(), Some(diagnostic))
    } else {
        (vec![text], None)
    }
}
