# Command Line

The command line of TGScribe: its usage, what it reads and writes, and its exit
codes.

## Usage

```text
Telegram Bot API message converter for Markdown, HTML, and plain text.

Usage: tgscribe [OPTIONS]

Options:
      --help     Print help
      --version  Print version
```

## Exit Codes

| Code | Meaning                                                                            |
| ---- | ---------------------------------------------------------------------------------- |
| `0`  | The command completed                                                              |
| `1`  | A failure to write standard output, or an unexpected failure, reported in one line |
| `2`  | The arguments are invalid                                                          |

## Diagnostics

| Prefix              | When                                     |
| ------------------- | ---------------------------------------- |
| `tgscribe: error: ` | A failure that sets a non-zero exit code |
