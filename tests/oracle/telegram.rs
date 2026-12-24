use verdigram::{MarkKind, Method, Request, Verdict};

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    Refused {
        error_code: i32,
        description: String,
    },
    Altered {
        read_back: String,
    },
    Marked {
        kinds: Vec<MarkKind>,
    },
}

pub(crate) fn check(text: &str) -> Result<(), Failure> {
    match verdigram::check(&Request::new(Method::SendMessage, text.as_bytes())) {
        Verdict::Refused(refused) => Err(Failure::Refused {
            error_code: refused.error_code(),
            description: refused.description().to_owned(),
        }),
        Verdict::Accepted(accepted) if accepted.text() != text => Err(Failure::Altered {
            read_back: accepted.text().to_owned(),
        }),
        Verdict::Accepted(accepted) if !accepted.marks().is_empty() => Err(Failure::Marked {
            kinds: accepted.marks().iter().map(|mark| mark.kind()).collect(),
        }),
        Verdict::Accepted(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_the_server_keeps_passes() {
        assert_eq!(check("Hello, world"), Ok(()));
    }

    #[test]
    fn a_text_the_server_refuses_fails_with_its_error() {
        assert!(matches!(
            check(""),
            Err(Failure::Refused {
                error_code: 400,
                ..
            })
        ));
    }

    #[test]
    fn a_text_the_server_alters_fails_with_the_text_read_back() {
        assert_eq!(
            check("Hello, world "),
            Err(Failure::Altered {
                read_back: "Hello, world".to_owned(),
            })
        );
    }

    #[test]
    fn a_text_left_to_telegrams_servers_fails_with_its_marks() {
        // The server's own limit counts code points, 2,049 here, while
        // Telegram's servers count UTF-16 code units, 4,098 here.
        let text = "\u{1f600}".repeat(2049);

        assert_eq!(
            check(&text),
            Err(Failure::Marked {
                kinds: vec![MarkKind::FieldLength],
            })
        );
    }
}
