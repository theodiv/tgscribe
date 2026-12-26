# Security Policy

## Supported Versions

Only the newest release receives security fixes.

## Reporting a Vulnerability

Report a vulnerability privately, never in a public issue or pull request: the
repository's Security tab opens
[Report a vulnerability](https://github.com/theodiv/tgscribe/security/advisories/new).
A report may also go by email to `theodiv@gmail.com`.

## Disclosure Process

The maintainer aims for these targets:

1. An acknowledgment of the report within **72 hours**.
2. A confirmation or a decline, with the severity assessed, within **7 days** of
   the report.
3. A fix developed and tested in the advisory's temporary private fork.
4. Disclosure coordinated with the reporter, within **30 days** of the
   confirmation, or later for a complex issue.
5. The patched release and the advisory published together.
6. The reporter credited in the advisory, unless they ask for anonymity.

## Threat Model

- **Markup injection** — text the Bot API server reads as markup could add
  links, mentions, or formatting the source never held, or fail the request. A
  plain text goes out as an `entities` message with no parse mode, so the server
  reads none of it as markup.
- **Text exposure** — a converter that reached the network, wrote files, kept
  state, or quoted its input in a diagnostic could expose the text it reads. A
  conversion opens no connection, writes no file, and keeps nothing between
  calls, and a diagnostic quotes none of the text, naming each character it
  reports by its code point.
- **Crashes** — a panic on input would end the bot or the script that converts
  it. Each failure an input causes is an error, never a panic, and the lints
  refuse `unwrap`, `expect`, and `panic!` outside the tests.
- **Unbounded work** — work that grows faster than the input could let a crafted
  text stall the caller. A conversion passes over the text at most once per
  stage, with no recursion and no regular expression.
- **Terminal injection** — an argument quoted in a diagnostic could forge a line
  or send escape sequences to the terminal. The command escapes each argument it
  quotes, and writes each diagnostic on one line.

## Out of Scope

- The behavior of the Bot API server itself: which texts it accepts, refuses, or
  changes. Report it on
  [telegram-bot-api's tracker](https://github.com/tdlib/telegram-bot-api/issues).
- The behavior of Telegram's servers and apps: how they store, deliver, and show
  a message. Report it to Telegram at `security@telegram.org`, as its
  [bug bounty program](https://core.telegram.org/bug-bounty) asks.
- The caller's own files and code: the bot's token, which TGScribe never reads,
  the text it converts, whose content TGScribe does not screen, and the chats it
  sends each message to.

## Hardening

- **Send no parse mode** with an `entities` message: turn off any default parse
  mode the bot's library applies, which would read the text as markup.
- **Cap the text** a bot takes from others before converting it: a conversion
  takes a text of any size, and its memory grows with the text and with its
  diagnostics, which can number one for each character.
- **Pin the version** in automated deployments, and read the changelog before
  upgrading.
