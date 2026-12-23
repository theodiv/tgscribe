//! Telegram Bot API message converter for Markdown, HTML, and plain text.
//!
//! # Features
//!
//! - `cli`: the command-line program, on by default; a library caller turns
//!   it off with `default-features = false`.

mod error;

pub use error::Error;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
