# Behavior

A conversion reads a text in a source format and gives its messages in a
target's form, each as a bot passes it to `sendMessage`, with its diagnostics;
its options name the source and the target. Everything else links here for what
a result means.

## Processing

| #   | Step                                                                               | Result                                                                                                                                                                                                                |
| --- | ---------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | The text is read in its source format                                              | A plain text is one run, each character as written but each line ending, a carriage return and a line feed or either alone, read as a line feed                                                                       |
| 2   | Each character the Bot API server would change is changed as the server changes it | A control character from U+0000 to U+001F other than a line feed becomes a space, U+2028 to U+202E, U+030A, U+0333, and U+033F go, and U+200E or U+200F before another of them becomes U+200C, each with a diagnostic |
| 3   | The spaces and line feeds at the text's ends go                                    | No diagnostic reports them                                                                                                                                                                                            |
| 4   | The run becomes messages                                                           | None for an empty text, none for a text of blank characters alone, which takes a `blank-text` diagnostic, and otherwise one message holding the whole text                                                            |
| 5   | Each message takes the target's form                                               | The `entities` target gives the message's `text`, with no parse mode                                                                                                                                                  |

## Diagnostics

Each diagnostic gives its code, a message, and the line and column of its
character in the input, each counted from 1, the column in code points; a line
ends at a line feed, a carriage return, or both in that order.

| Code                    | Condition                                                                             | Result                                                                                            |
| ----------------------- | ------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| `control-character`     | A control character from U+0000 to U+001F other than a line feed or a carriage return | It becomes a space                                                                                |
| `unsupported-character` | U+2028 to U+202E, U+030A, U+0333, or U+033F                                           | It goes                                                                                           |
| `unsupported-character` | U+200E or U+200F before another of them                                               | It becomes U+200C                                                                                 |
| `blank-text`            | A text of blank characters alone                                                      | It makes no message, and the diagnostic gives the first of its characters that steps 2 and 3 keep |

## Guarantees

- A conversion never fails.
- Every character of the text reaches the messages, in order, but the spaces and
  line feeds at its ends and what a diagnostic reports; each line ending arrives
  as a line feed.
- A diagnostic quotes no text of the input, and names each character it reports
  by its code point.
- A conversion sends nothing and opens no connection.

The [security policy](../SECURITY.md) covers threats, and how to report them.

## Out of Scope

- Sending a message — the bot passes each message's `text` to `sendMessage`.
- `sendMessage`'s other parameters, such as `chat_id` — the bot sets each one.
- The entities Telegram finds in a text, such as URLs and hashtags — the bot
  reads them from the sent message.

## Terms

**blank character** — a character the Bot API server counts as no text: a space,
a line feed, U+00A0, U+1680, U+180E, U+2000 to U+200F, U+202F, U+205F, U+2800,
U+3000, U+FEFF, U+FFFC, or U+E0000 to U+E007F.
