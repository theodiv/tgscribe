# Changelog

All notable changes to TGScribe are recorded in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and
the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Add `convert`, which converts a text into messages for the Bot API from the
  `Source` and `Target` that `Options` names.
- Add `Source::Plain`, which reads a text with every character as written, each
  line ending as a line feed.
- Add `Target::Entities`, which gives each message's `text` with no parse mode.
- Make each message's text one the Bot API server keeps exactly as sent.
- Add `Conversion::diagnostics`, each with a `Code`, a message, and its line and
  column in the input.
- Drop a text of blank characters alone with a `blank-text` diagnostic.
