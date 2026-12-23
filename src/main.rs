//! The command line of TGScribe: it alone parses the arguments, writes
//! what callers read, and maps each failure to its exit code.

use std::env;
use std::ffi::OsStr;
use std::fmt;
use std::io::{self, Write};
use std::process::ExitCode;

const PROGRAM: &str = env!("CARGO_BIN_NAME");

const VERSION: &str = concat!(env!("CARGO_BIN_NAME"), " ", env!("CARGO_PKG_VERSION"));

const HELP: &str = "\
Telegram Bot API message converter for Markdown, HTML, and plain text.

Usage: tgscribe [OPTIONS]

Options:
      --help     Print help
      --version  Print version";

enum Exit {
    Ok = 0,
    Failure = 1,
    Usage = 2,
}

impl From<Exit> for ExitCode {
    fn from(exit: Exit) -> Self {
        Self::from(exit as u8)
    }
}

fn main() -> ExitCode {
    let exit = match env::args_os().nth(1) {
        None => Exit::Ok,
        Some(arg) if arg == "--help" => write_line(HELP),
        Some(arg) if arg == "--version" => write_line(VERSION),
        Some(arg) => usage(&arg),
    };
    exit.into()
}

fn write_line(line: &str) -> Exit {
    let mut stdout = io::stdout().lock();
    match writeln!(stdout, "{line}") {
        Ok(()) => Exit::Ok,
        Err(error) => {
            report(format_args!("cannot write the output: {error}"));
            Exit::Failure
        }
    }
}

fn usage(arg: &OsStr) -> Exit {
    let arg = arg.to_string_lossy();
    report(format_args!("unexpected argument '{}'", arg.escape_debug()));
    Exit::Usage
}

fn report(message: fmt::Arguments<'_>) {
    let mut stderr = io::stderr().lock();
    // The exit code reports the error where the diagnostic cannot be written.
    let _ = writeln!(stderr, "{PROGRAM}: error: {message}");
}
