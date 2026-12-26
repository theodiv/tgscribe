//! Telegram Bot API message converter for Markdown, HTML, and plain text.
//!
//! It converts plain text into messages for Telegram's Bot API, each in the
//! form a bot passes to `sendMessage`, for bots and scripts that relay text
//! they did not write.
//!
//! # Examples
//!
//! ```
//! use tgscribe::{Options, Source, Target, convert};
//!
//! let options = Options::new(Source::Plain, Target::Entities);
//! let conversion = convert("Deploy finished: 3 services updated", &options)?;
//! let messages = conversion.messages();
//! let texts: Vec<&str> = messages.iter().map(|m| m.text()).collect();
//! assert_eq!(texts, ["Deploy finished: 3 services updated"]);
//! # Ok::<(), tgscribe::Error>(())
//! ```
//!
//! # Features
//!
//! - `cli`: the command-line program, on by default; a library caller turns
//!   it off with `default-features = false`.

mod conversion;
mod encode;
mod error;
mod fit;
mod lower;
mod model;
mod parse;

pub use conversion::{Conversion, Input, Message, Options, Source, Target, convert};
pub use error::Error;
pub use model::{Code, Diagnostic};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
