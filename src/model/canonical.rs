use crate::model::Formatted;

pub(crate) struct Canonical {
    text: String,
}

impl Canonical {
    pub(crate) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub(crate) fn into_text(self) -> String {
        self.text
    }
}

pub(crate) fn canonicalize(formatted: Formatted) -> Canonical {
    Canonical {
        text: formatted.text,
    }
}
