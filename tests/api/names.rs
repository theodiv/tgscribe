use std::fs;
use std::path::Path;

use tgscribe::Code;

fn reference_codes() -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/behavior.md");
    let text = fs::read_to_string(path).expect("the reference reads");
    let (_, section) = text
        .split_once("\n## Diagnostics\n")
        .expect("the reference has a Diagnostics section");
    let section = section.split("\n## ").next().unwrap_or(section);
    let mut codes: Vec<String> = section
        .lines()
        .filter_map(|line| line.strip_prefix("| `"))
        .filter_map(|row| row.split_once('`'))
        .map(|(code, _)| code.to_owned())
        .collect();
    codes.dedup();
    codes
}

#[test]
fn each_code_is_named_as_the_reference_lists_it() {
    let codes = [
        Code::ControlCharacter,
        Code::UnsupportedCharacter,
        Code::BlankText,
    ];
    let names: Vec<&str> = codes.iter().map(|code| code.as_str()).collect();

    assert_eq!(reference_codes(), names);
}
