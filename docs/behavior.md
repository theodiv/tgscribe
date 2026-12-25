# Behavior

A conversion reads a text in a source format and gives its messages in a
target's form, each as a bot passes it to `sendMessage`; its options name the
source and the target. Everything else links here for what a result means.

## Processing

| #   | Step                                  | Result                                                                   |
| --- | ------------------------------------- | ------------------------------------------------------------------------ |
| 1   | The text is read in its source format | A plain text is one run, each character as written                       |
| 2   | The run becomes messages              | None for an empty text, and otherwise one message holding the whole text |
| 3   | Each message takes the target's form  | The `entities` target gives the message's `text`, with no parse mode     |

## Guarantees

- A conversion never fails.
- Every character of the text reaches the messages, in order.
- A conversion sends nothing and opens no connection.

The [security policy](../SECURITY.md) covers threats, and how to report them.

## Out of Scope

- Sending a message — the bot passes each message's `text` to `sendMessage`.
- `sendMessage`'s other parameters, such as `chat_id` — the bot sets each one.
- The entities Telegram finds in a text, such as URLs and hashtags — the bot
  reads them from the sent message.
