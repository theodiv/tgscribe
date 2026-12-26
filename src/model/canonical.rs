use crate::model::{Change, Code, Diagnostic, Formatted, Origin, Position, positioned};

/// Formatted text in the form the Bot API server keeps: none of the characters
/// it changes, and no space or line feed at either end.
pub(crate) struct Canonical {
    text: String,
    origins: Vec<Origin>,
}

impl Canonical {
    pub(crate) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub(crate) fn is_blank(&self) -> bool {
        self.text.chars().all(is_blank)
    }

    pub(crate) fn start(&self) -> Position {
        self.origins
            .first()
            .map_or(Position::START, |origin| origin.position)
    }

    pub(crate) fn into_text(self) -> String {
        self.text
    }
}

struct Builder {
    text: String,
    origins: Vec<Origin>,
    next: Option<Position>,
    /// A directional mark the next character kept decides, which the server
    /// turns into U+200C where that character is a directional mark too.
    held: Option<(char, Position)>,
    diagnostics: Vec<Diagnostic>,
    /// The diagnostics of the characters dropped after the held mark, which
    /// follow its own.
    waiting: Vec<Diagnostic>,
}

impl Builder {
    fn with_capacity(capacity: usize) -> Self {
        Self {
            text: String::with_capacity(capacity),
            origins: Vec::new(),
            next: None,
            held: None,
            diagnostics: Vec::new(),
            waiting: Vec::new(),
        }
    }

    fn keep(&mut self, c: char, position: Position) {
        if let Some((mark, mark_position)) = self.held.take() {
            if is_directional_mark(c) {
                let change = Change::Replaced {
                    character: mark,
                    by: '\u{200c}',
                };
                self.diagnostics.push(Diagnostic::new(
                    Code::UnsupportedCharacter,
                    change,
                    mark_position,
                ));
                self.push('\u{200c}', mark_position);
            } else {
                self.push(mark, mark_position);
            }
            self.diagnostics.append(&mut self.waiting);
        }

        if is_directional_mark(c) {
            self.held = Some((c, position));
        } else {
            self.push(c, position);
        }
    }

    fn report(&mut self, diagnostic: Diagnostic) {
        if self.held.is_some() {
            self.waiting.push(diagnostic);
        } else {
            self.diagnostics.push(diagnostic);
        }
    }

    fn push(&mut self, c: char, position: Position) {
        if self.text.is_empty() && matches!(c, ' ' | '\n') {
            return;
        }

        if self.next != Some(position) {
            self.origins.push(Origin {
                offset: self.text.len(),
                position,
            });
        }
        self.text.push(c);
        self.next = Some(position.after(c));
    }

    fn finish(mut self) -> (Canonical, Vec<Diagnostic>) {
        if let Some((mark, position)) = self.held.take() {
            self.push(mark, position);
            self.diagnostics.append(&mut self.waiting);
        }

        let end = self.text.trim_end_matches([' ', '\n']).len();
        self.text.truncate(end);
        self.origins.retain(|origin| origin.offset < end);

        let canonical = Canonical {
            text: self.text,
            origins: self.origins,
        };
        (canonical, self.diagnostics)
    }
}

/// Returns what the server does with `c` as it cleans a text, none where it
/// keeps it.
fn clean(c: char) -> Option<(Code, Change)> {
    match c {
        '\n' => None,
        '\r' => Some((Code::ControlCharacter, Change::Dropped(c))),
        '\0'..='\u{1f}' => Some((
            Code::ControlCharacter,
            Change::Replaced {
                character: c,
                by: ' ',
            },
        )),
        '\u{2028}'..='\u{202e}' | '\u{30a}' | '\u{333}' | '\u{33f}' => {
            Some((Code::UnsupportedCharacter, Change::Dropped(c)))
        }
        _ => None,
    }
}

fn is_directional_mark(c: char) -> bool {
    matches!(c, '\u{200e}' | '\u{200f}')
}

fn is_blank(c: char) -> bool {
    matches!(
        c,
        ' ' | '\n'
            | '\u{a0}'
            | '\u{1680}'
            | '\u{180e}'
            | '\u{2000}'..='\u{200f}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{2800}'
            | '\u{3000}'
            | '\u{feff}'
            | '\u{fffc}'
            | '\u{e0000}'..='\u{e007f}'
    )
}

/// Returns `formatted` in the form the Bot API server keeps, with a diagnostic
/// for each character it changes, in input order; the spaces and line feeds
/// it trims from either end go unreported.
pub(crate) fn canonicalize(formatted: Formatted) -> (Canonical, Vec<Diagnostic>) {
    let mut builder = Builder::with_capacity(formatted.text.len());
    for (c, position) in positioned(&formatted.text, &formatted.origins) {
        let Some((code, change)) = clean(c) else {
            builder.keep(c, position);
            continue;
        };
        let diagnostic = Diagnostic::new(code, change, position);
        match change {
            Change::Replaced { by, .. } => {
                builder.keep(by, position);
                builder.report(diagnostic);
            }
            Change::Dropped(_) | Change::Unsent => builder.report(diagnostic),
        }
    }
    builder.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_carriage_return_is_dropped_and_reported_at_its_place() {
        let formatted = Formatted {
            text: "a\rb".to_owned(),
            origins: vec![Origin {
                offset: 0,
                position: Position::START,
            }],
        };

        let (canonical, diagnostics) = canonicalize(formatted);

        assert_eq!(canonical.into_text(), "ab");
        let reports: Vec<(Code, Position)> = diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.code(), diagnostic.position()))
            .collect();
        assert_eq!(
            reports,
            [(Code::ControlCharacter, Position { line: 1, column: 2 })]
        );
    }
}
