# TGScribe

Turn any text into messages Telegram never refuses.

[![MSRV: 1.85+](https://img.shields.io/badge/dynamic/toml?url=https://raw.githubusercontent.com/theodiv/tgscribe/main/Cargo.toml&query=$.workspace.package['rust-version']&style=flat-square&label=MSRV)](https://www.rust-lang.org/tools/install)
[![CI](https://img.shields.io/github/actions/workflow/status/theodiv/tgscribe/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/theodiv/tgscribe/actions/workflows/ci.yml)

---

## Status

Pre-release: TGScribe is in development and nothing is published. The first
release is `0.1.0`; the
[changelog](https://github.com/theodiv/tgscribe/blob/main/CHANGELOG.md) records
every change until then.

## Overview

TGScribe converts plain text into messages for Telegram's Bot API, each in the
form a bot passes to `sendMessage`. It serves the developers of bots and scripts
that relay text they did not write, such as an LLM's reply or a CI job's result.
Sending each message stays with the caller.

## Features

- **No escaping to get wrong** — a plain text goes out with no parse mode, so no
  character of it, `<` and `*` included, can fail a request with
  `can't parse entities`.
- **Read back as sent** — a text goes out in the form the Bot API server keeps,
  so the bot reads each message back exactly as it sent it, and diagnostics name
  the characters changed on the way, such as a tab.
- **Offline** — a conversion needs no token and opens no connection.

## Example

This plain text becomes one message, every character as written:

```rust
use tgscribe::{Error, Options, Source, Target, convert};

fn main() -> Result<(), Error> {
    let options = Options::new(Source::Plain, Target::Entities);
    let conversion = convert("Deploy finished: CPU < 80% on *all* nodes", &options)?;

    let texts: Vec<&str> = conversion.messages().iter().map(|m| m.text()).collect();
    assert_eq!(texts, ["Deploy finished: CPU < 80% on *all* nodes"]);
    Ok(())
}
```

## Requirements

Rust 1.85 or later. No runtime dependencies.

## Documentation

- [Command Line](https://github.com/theodiv/tgscribe/blob/main/docs/cli.md) —
  the command line: its usage, what it reads and writes, and its exit codes.
- [Behavior](https://github.com/theodiv/tgscribe/blob/main/docs/behavior.md) —
  what a conversion does with its input, and what its result guarantees.
- [Compatibility](https://github.com/theodiv/tgscribe/blob/main/docs/compatibility.md)
  — what a release may change, and what stays stable.

## Contributing

The development setup, the gates, and the pull request process are in the
[contributing guide](https://github.com/theodiv/tgscribe/blob/main/CONTRIBUTING.md).

## Code of Conduct

Every participant follows the
[code of conduct](https://github.com/theodiv/tgscribe/blob/main/CODE_OF_CONDUCT.md).

## Changelog

Every change is recorded in the
[changelog](https://github.com/theodiv/tgscribe/blob/main/CHANGELOG.md).

## Security

The [security policy](https://github.com/theodiv/tgscribe/blob/main/SECURITY.md)
says how to report a vulnerability, and how its fix is disclosed.

---

Distributed under the
[MIT License](https://github.com/theodiv/tgscribe/blob/main/LICENSE-MIT) or the
[Apache License 2.0](https://github.com/theodiv/tgscribe/blob/main/LICENSE-APACHE),
at your option.
