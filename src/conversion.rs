use crate::encode;
use crate::error::Error;
use crate::fit;
use crate::lower;
use crate::model::Diagnostic;
use crate::model::canonical::canonicalize;
use crate::parse;

/// The text a conversion reads.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Input<'a> {
    text: &'a str,
}

impl<'a> From<&'a str> for Input<'a> {
    fn from(text: &'a str) -> Self {
        Self { text }
    }
}

/// The format a conversion reads its input in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Source {
    /// Plain text, each character read as written, markup characters
    /// included, but each line ending, a carriage return and a line feed or
    /// either alone, read as a line feed.
    Plain,
}

/// The form a conversion gives each message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Target {
    /// A `text` that takes no parse mode.
    Entities,
}

/// The settings of a conversion.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Options {
    source: Source,
    target: Target,
}

impl Options {
    /// Returns the options of a conversion from `source` to `target`.
    pub fn new(source: Source, target: Target) -> Self {
        Self { source, target }
    }
}

/// The result of a conversion.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Conversion {
    messages: Vec<Message>,
    diagnostics: Vec<Diagnostic>,
}

impl Conversion {
    /// Returns the messages in the order a bot sends them, none when nothing
    /// remains to send.
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// Returns the conversion's diagnostics in input order: one for each
    /// character it replaced or dropped, other than the line endings it read
    /// as line feeds and the spaces and line feeds it trimmed from the text's
    /// ends, and one for each text it made no message of.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}

/// A message, as a bot passes it to the Bot API's `sendMessage`.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Message {
    text: String,
}

impl Message {
    /// Returns the message's text, `sendMessage`'s `text` parameter.
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// Converts `input` from the source that `options` names into messages in its
/// target's form.
///
/// # Errors
///
/// Returns no error: every [`Source`] converts to every [`Target`].
///
/// # Examples
///
/// ```
/// use tgscribe::{Options, Source, Target, convert};
///
/// let options = Options::new(Source::Plain, Target::Entities);
/// let conversion = convert("2 < 3 & *not bold*", &options)?;
/// let messages = conversion.messages();
/// let texts: Vec<&str> = messages.iter().map(|m| m.text()).collect();
/// assert_eq!(texts, ["2 < 3 & *not bold*"]);
/// # Ok::<(), tgscribe::Error>(())
/// ```
pub fn convert<'a>(input: impl Into<Input<'a>>, options: &Options) -> Result<Conversion, Error> {
    let Input { text } = input.into();
    let document = match options.source {
        Source::Plain => parse::plain(text),
    };
    let formatted = lower::document(document);
    let (canonical, mut diagnostics) = canonicalize(formatted);

    let (parts, dropped) = fit::split(canonical);
    if let Some(dropped) = dropped {
        let at = diagnostics.partition_point(|earlier| earlier.position() <= dropped.position());
        diagnostics.insert(at, dropped);
    }
    let messages = parts
        .into_iter()
        .map(|part| match options.target {
            Target::Entities => Message {
                text: encode::entities(part),
            },
        })
        .collect();

    Ok(Conversion {
        messages,
        diagnostics,
    })
}
