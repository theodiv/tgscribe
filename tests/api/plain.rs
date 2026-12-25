use tgscribe::{Error, Options, Source, Target, convert};

use crate::oracle::telegram::check;

fn texts(input: &str) -> Result<Vec<String>, Error> {
    let options = Options::new(Source::Plain, Target::Entities);
    let conversion = convert(input, &options)?;
    Ok(conversion
        .messages()
        .iter()
        .map(|message| message.text().to_owned())
        .collect())
}

#[test]
fn plain_text_becomes_one_message_with_its_text_as_written() -> Result<(), Error> {
    let cases = [
        ("one line", "Deploy finished: 3 services updated in 42 s."),
        (
            "lines and paragraphs",
            "Build #1093 passed.\n\nChanges:\n- Retry the upload once\n- Pin the toolchain",
        ),
        (
            "emoji sequences",
            "Shipped \u{1f680} by \u{1f469}\u{200d}\u{1f4bb}, \
             cheered by \u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467} in \u{1f1ec}\u{1f1f7}",
        ),
        (
            "combining marks",
            "Cafe\u{301}, nai\u{308}ve, and Zo\u{308}e",
        ),
        (
            "right-to-left text",
            "\u{645}\u{631}\u{62d}\u{628}\u{627} and \u{5e9}\u{5dc}\u{5d5}\u{5dd}",
        ),
        (
            "markup characters",
            "2 < 3 & 4 > 1, *not bold*, _not italic_, `not code`, <b>not bold</b>",
        ),
    ];
    for (name, input) in cases {
        let texts = texts(input)?;
        assert_eq!(texts, [input], "{name}");
        for text in &texts {
            assert_eq!(check(text), Ok(()), "{name}");
        }
    }

    Ok(())
}

#[test]
fn an_empty_text_becomes_no_message() -> Result<(), Error> {
    assert_eq!(texts("")?, Vec::<String>::new());
    Ok(())
}
