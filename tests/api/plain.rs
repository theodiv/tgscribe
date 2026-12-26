use tgscribe::{Code, Conversion, Error, Options, Source, Target, convert};

use crate::oracle::telegram::{Failure, check};

type Report = (Code, usize, usize);

fn plain(input: &str) -> Result<Conversion, Error> {
    convert(input, &Options::new(Source::Plain, Target::Entities))
}

fn texts(conversion: &Conversion) -> Vec<&str> {
    conversion
        .messages()
        .iter()
        .map(|message| message.text())
        .collect()
}

fn reports(conversion: &Conversion) -> Vec<Report> {
    conversion
        .diagnostics()
        .iter()
        .map(|diagnostic| (diagnostic.code(), diagnostic.line(), diagnostic.column()))
        .collect()
}

fn assert_kept(conversion: &Conversion, name: &str) {
    for text in texts(conversion) {
        assert_eq!(check(text), Ok(()), "{name}");
    }
}

fn is_refused(input: &str) -> bool {
    matches!(check(input), Err(Failure::Refused { .. }))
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
        let conversion = plain(input)?;
        assert_eq!(texts(&conversion), [input], "{name}");
        assert!(conversion.diagnostics().is_empty(), "{name}");
        assert_kept(&conversion, name);
    }

    Ok(())
}

#[test]
fn an_empty_text_or_one_of_spaces_and_line_feeds_becomes_no_message() -> Result<(), Error> {
    let cases = [
        ("empty", ""),
        ("spaces", "   "),
        ("line feeds", "\n\n"),
        ("line endings and spaces", " \r\n \r "),
    ];
    for (name, input) in cases {
        let conversion = plain(input)?;
        assert!(conversion.messages().is_empty(), "{name}");
        assert!(conversion.diagnostics().is_empty(), "{name}");
    }

    Ok(())
}

#[test]
fn each_line_ending_becomes_a_line_feed() -> Result<(), Error> {
    let conversion = plain("Build #1093\r\nTests passed\rDeploy started\r\n")?;

    assert_eq!(
        texts(&conversion),
        ["Build #1093\nTests passed\nDeploy started"]
    );
    assert!(conversion.diagnostics().is_empty());
    assert_kept(&conversion, "line endings");
    Ok(())
}

#[test]
fn spaces_and_line_feeds_at_the_ends_go_unreported() -> Result<(), Error> {
    let conversion = plain(" \n Build passed \n\n ")?;

    assert_eq!(texts(&conversion), ["Build passed"]);
    assert!(conversion.diagnostics().is_empty());
    assert_kept(&conversion, "ends");
    Ok(())
}

#[test]
fn each_control_character_becomes_a_space_reported_at_its_place() -> Result<(), Error> {
    for c in ('\0'..='\u{1f}').filter(|c| !matches!(c, '\n' | '\r')) {
        let name = format!("U+{:04X}", u32::from(c));
        let conversion = plain(&format!("a{c}b"))?;
        assert_eq!(texts(&conversion), ["a b"], "{name}");
        assert_eq!(
            reports(&conversion),
            [(Code::ControlCharacter, 1, 2)],
            "{name}"
        );
        assert_kept(&conversion, &name);
    }

    Ok(())
}

#[test]
fn a_control_character_at_an_end_is_reported_though_its_space_goes() -> Result<(), Error> {
    let conversion = plain("\tBuild passed\u{1b}")?;

    assert_eq!(texts(&conversion), ["Build passed"]);
    assert_eq!(
        reports(&conversion),
        [
            (Code::ControlCharacter, 1, 1),
            (Code::ControlCharacter, 1, 14)
        ]
    );
    assert_kept(&conversion, "ends");
    Ok(())
}

#[test]
fn each_unsupported_character_is_dropped_reported_at_its_place() -> Result<(), Error> {
    for c in ('\u{2028}'..='\u{202e}').chain(['\u{30a}', '\u{333}', '\u{33f}']) {
        let name = format!("U+{:04X}", u32::from(c));
        let conversion = plain(&format!("a{c}b"))?;
        assert_eq!(texts(&conversion), ["ab"], "{name}");
        assert_eq!(
            reports(&conversion),
            [(Code::UnsupportedCharacter, 1, 2)],
            "{name}"
        );
        assert_kept(&conversion, &name);
    }

    Ok(())
}

#[test]
fn a_directional_mark_before_another_becomes_u200c_reported_at_its_place() -> Result<(), Error> {
    type Case<'a> = (&'a str, &'a str, &'a str, &'a [Report]);
    let unsupported = Code::UnsupportedCharacter;
    let cases: [Case<'_>; 5] = [
        (
            "a pair",
            "a\u{200e}\u{200e}b",
            "a\u{200c}\u{200e}b",
            &[(unsupported, 1, 2)],
        ),
        (
            "a run of three",
            "a\u{200f}\u{200e}\u{200f}b",
            "a\u{200c}\u{200c}\u{200f}b",
            &[(unsupported, 1, 2), (unsupported, 1, 3)],
        ),
        (
            "a pair around a dropped character",
            "a\u{200e}\u{202a}\u{200e}b",
            "a\u{200c}\u{200e}b",
            &[(unsupported, 1, 2), (unsupported, 1, 3)],
        ),
        (
            "a pair around a space",
            "a\u{200e} \u{200e}b",
            "a\u{200e} \u{200e}b",
            &[],
        ),
        ("one mark", "a\u{200f}b", "a\u{200f}b", &[]),
    ];
    for (name, input, expected, expected_reports) in cases {
        let conversion = plain(input)?;
        assert_eq!(texts(&conversion), [expected], "{name}");
        assert_eq!(reports(&conversion), expected_reports, "{name}");
        assert_kept(&conversion, name);
    }

    Ok(())
}

#[test]
fn a_text_of_blank_characters_alone_becomes_no_message_reported_at_its_first() -> Result<(), Error>
{
    let blanks = [
        '\u{a0}', '\u{1680}', '\u{180e}', '\u{202f}', '\u{205f}', '\u{2800}', '\u{3000}',
        '\u{feff}', '\u{fffc}',
    ]
    .into_iter()
    .chain('\u{2000}'..='\u{200f}')
    .chain('\u{e0000}'..='\u{e007f}');
    for c in blanks {
        let input = c.to_string();
        let name = format!("U+{:04X}", u32::from(c));
        let conversion = plain(&input)?;
        assert!(conversion.messages().is_empty(), "{name}");
        assert_eq!(reports(&conversion), [(Code::BlankText, 1, 1)], "{name}");
        assert!(is_refused(&input), "{name}");
    }

    let cases: [(&str, &str, &[Report]); 4] = [
        (
            "a mix",
            " \u{3000}\u{200b}\n\u{2800} ",
            &[(Code::BlankText, 1, 2)],
        ),
        (
            "after a dropped character",
            "\u{2028}\u{3000}",
            &[(Code::UnsupportedCharacter, 1, 1), (Code::BlankText, 1, 2)],
        ),
        (
            "before a control character",
            " \u{3000}\t",
            &[(Code::BlankText, 1, 2), (Code::ControlCharacter, 1, 3)],
        ),
        (
            "a run of directional marks",
            "\u{200e}\u{200e}",
            &[(Code::UnsupportedCharacter, 1, 1), (Code::BlankText, 1, 1)],
        ),
    ];
    for (name, input, expected_reports) in cases {
        let conversion = plain(input)?;
        assert!(conversion.messages().is_empty(), "{name}");
        assert_eq!(reports(&conversion), expected_reports, "{name}");
        assert!(is_refused(input), "{name}");
    }

    Ok(())
}

#[test]
fn a_diagnostic_counts_lines_by_line_endings_and_columns_in_code_points() -> Result<(), Error> {
    let cases = [
        ("after a line feed", "ok\nok\u{1}", (2, 3)),
        (
            "after a carriage return and a line feed",
            "ok\r\nok\u{1}",
            (2, 3),
        ),
        ("after a carriage return alone", "ok\rok\rok\u{1}", (3, 3)),
        (
            "after a character outside the BMP",
            "\u{1f680}\u{1}",
            (1, 2),
        ),
        ("after a combining mark", "e\u{301}\u{1}", (1, 3)),
    ];
    for (name, input, (line, column)) in cases {
        let conversion = plain(input)?;
        assert_eq!(
            reports(&conversion),
            [(Code::ControlCharacter, line, column)],
            "{name}"
        );
    }

    Ok(())
}

#[test]
fn a_diagnostic_quotes_no_text_of_the_input() -> Result<(), Error> {
    let cases = [
        ("a control character", "hunter2\u{1}token"),
        ("a dropped character", "hunter2\u{2028}token"),
        ("a directional mark", "hunter2\u{200e}\u{200e}token"),
        ("a blank text", "\u{3000}\u{a0}"),
    ];
    for (name, input) in cases {
        let conversion = plain(input)?;
        assert!(!conversion.diagnostics().is_empty(), "{name}");
        for diagnostic in conversion.diagnostics() {
            let message = diagnostic.message();
            assert!(
                !message.contains("hunter2") && !message.contains("token"),
                "{name}: {message}"
            );
            assert!(
                message.chars().all(|c| c == ' ' || c.is_ascii_graphic()),
                "{name}: {message:?}"
            );
        }
    }

    Ok(())
}

#[test]
fn each_character_of_the_bmp_and_each_tag_converts_to_text_the_server_keeps() -> Result<(), Error> {
    // The server's rules name characters of the BMP and the tags alone, so the
    // other planes would add time and no case.
    let characters = ('\0'..='\u{ffff}').chain('\u{e0000}'..='\u{e007f}');
    for c in characters {
        for input in [c.to_string(), format!("a{c}b")] {
            let conversion = plain(&input)?;
            for text in texts(&conversion) {
                assert_eq!(check(text), Ok(()), "U+{:04X}", u32::from(c));
            }
            if conversion.messages().is_empty() {
                assert!(is_refused(&input), "U+{:04X}", u32::from(c));
            }
            // A text changes unreported only by its line endings and by the
            // spaces and line feeds at its ends.
            let changed = texts(&conversion) != [input.as_str()];
            if changed && conversion.diagnostics().is_empty() {
                assert!(matches!(c, ' ' | '\n' | '\r'), "U+{:04X}", u32::from(c));
            }
        }
    }

    Ok(())
}
