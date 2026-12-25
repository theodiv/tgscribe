use crate::model::canonical::Canonical;

/// Encodes a part as the `text` of an `entities` message.
pub(crate) fn entities(part: Canonical) -> String {
    part.into_text()
}
