pub(crate) mod canonical;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Position {
    pub(crate) line: usize,
    pub(crate) column: usize,
}

impl Position {
    pub(crate) const START: Self = Self { line: 1, column: 1 };

    pub(crate) fn after(self, c: char) -> Self {
        if c == '\n' {
            Self {
                line: self.line.saturating_add(1),
                column: 1,
            }
        } else {
            Self {
                line: self.line,
                column: self.column.saturating_add(1),
            }
        }
    }
}

/// The input position of the character at a byte offset of a text; each
/// character up to the next origin takes the position its predecessor's
/// advances to.
pub(crate) struct Origin {
    pub(crate) offset: usize,
    pub(crate) position: Position,
}

pub(crate) struct Document {
    pub(crate) nodes: Vec<Node>,
}

pub(crate) enum Node {
    Text { text: String, start: Position },
}

pub(crate) struct Formatted {
    pub(crate) text: String,
    pub(crate) origins: Vec<Origin>,
}

pub(crate) fn positioned<'a>(
    text: &'a str,
    origins: &'a [Origin],
) -> impl Iterator<Item = (char, Position)> + 'a {
    let mut origins = origins.iter().peekable();
    let mut next = Position::START;
    text.char_indices().map(move |(offset, c)| {
        let mut position = next;
        while let Some(origin) = origins.next_if(|origin| origin.offset <= offset) {
            position = origin.position;
        }
        next = position.after(c);
        (c, position)
    })
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Change {
    Replaced { character: char, by: char },
    Dropped(char),
    Unsent,
}

/// A change a conversion made to its input, or a part of the input that no
/// message holds.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Diagnostic {
    code: Code,
    change: Change,
    position: Position,
}

impl Diagnostic {
    pub(crate) fn new(code: Code, change: Change, position: Position) -> Self {
        Self {
            code,
            change,
            position,
        }
    }

    /// Returns what the diagnostic reports.
    pub fn code(&self) -> Code {
        self.code
    }

    /// Returns the diagnostic's message, one clause that quotes no text of the
    /// input and names each character it reports by its code point.
    pub fn message(&self) -> String {
        let subject = match self.code {
            Code::ControlCharacter => "control character",
            Code::UnsupportedCharacter => "unsupported character",
            Code::BlankText => "text of blank characters alone",
        };
        match self.change {
            Change::Replaced { character, by: ' ' } => {
                let code_point = u32::from(character);
                format!("{subject} U+{code_point:04X} becomes a space")
            }
            Change::Replaced { character, by } => {
                let (code_point, by) = (u32::from(character), u32::from(by));
                format!("{subject} U+{code_point:04X} becomes U+{by:04X}")
            }
            Change::Dropped(character) => {
                let code_point = u32::from(character);
                format!("{subject} U+{code_point:04X} is dropped")
            }
            Change::Unsent => format!("a {subject} makes no message"),
        }
    }

    /// Returns the line of the input where the diagnostic's character stands,
    /// counted from 1.
    pub fn line(&self) -> usize {
        self.position.line
    }

    /// Returns the column of the input where the diagnostic's character
    /// stands, counted from 1 in code points.
    pub fn column(&self) -> usize {
        self.position.column
    }

    pub(crate) fn position(&self) -> Position {
        self.position
    }
}

/// What a diagnostic reports, each code named as [`Code::as_str`] spells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Code {
    /// A control character from U+0000 to U+001F other than a line feed,
    /// which the Bot API server turns into a space, or drops where it is a
    /// carriage return.
    ControlCharacter,
    /// Another character the Bot API server does not keep as written, which
    /// it drops or replaces.
    UnsupportedCharacter,
    /// A text of characters the Bot API server counts as blank alone, which it
    /// refuses, so the text makes no message.
    BlankText,
}

impl Code {
    /// Returns the code's name, such as `blank-text`, which every surface
    /// spells alike.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ControlCharacter => "control-character",
            Self::UnsupportedCharacter => "unsupported-character",
            Self::BlankText => "blank-text",
        }
    }
}
