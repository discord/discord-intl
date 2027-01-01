use crate::harness;
use discord_intl_validator::validators::NoStraightQuotes;
use discord_intl_validator::{DiagnosticName, ValueDiagnostic};

fn validate(content: &str) -> Vec<ValueDiagnostic> {
    harness::validate_with(
        &harness::raw_message(content),
        NoStraightQuotes::new("en-US".into()),
    )
    .unwrap_or_default()
}

#[test]
fn reports_paired_quotes_in_prose() {
    for (text, span) in [
        ("Say 'hello' today", (4, 11)),
        ("Say \"hello\" today", (4, 11)),
        ("é 'hello'", (3, 10)),
    ] {
        let diagnostics = validate(text);
        assert_eq!(diagnostics.len(), 1, "{text}");
        assert_eq!(diagnostics[0].name, DiagnosticName::NoStraightQuotes);
        assert_eq!(diagnostics[0].span, Some(span));
        assert!(diagnostics[0].fixes.is_empty());
    }
}

#[test]
fn ignores_apostrophes_typographic_quotes_and_code() {
    for text in [
        "don't stop",
        "users' settings",
        "Say ‘hello’ or “goodbye”",
        "`echo \"hello\"`",
        "Unmatched 'quote",
    ] {
        assert!(validate(text).is_empty(), "{text}");
    }
}

#[test]
fn reports_multiple_pairs_and_nested_icu_prose() {
    assert_eq!(validate("Say 'one' and \"two\"").len(), 2);
    assert_eq!(
        validate("{count, plural, one {'one'} other {other}}").len(),
        1
    );
}
