use crate::harness;
use discord_intl_validator::validators::NoUnknownOrdinalLocale;
use discord_intl_validator::{DiagnosticName, TextRange};

fn validate(locale: &str, content: &str) -> Vec<(DiagnosticName, TextRange, String)> {
    let message = harness::raw_message(content);
    harness::summarize(
        &harness::validate_with(&message, NoUnknownOrdinalLocale::new(locale.into()))
            .unwrap_or(vec![]),
    )
}

fn unknown(span: TextRange) -> (DiagnosticName, TextRange, String) {
    (
        DiagnosticName::NoUnknownOrdinalLocale,
        span,
        "Ordinal rules are unavailable for the locale".into(),
    )
}

#[test]
fn known_locales_are_allowed() {
    for locale in ["en", "en-US", "pt-BR", "zh-TW"] {
        assert_eq!(
            validate(locale, "{n, selectordinal, one {#} other {#}}"),
            vec![],
            "{locale}"
        );
    }
}

#[test]
fn arms_in_unknown_locales_are_reported() {
    for locale in ["", "xx", "tlh"] {
        assert_eq!(
            validate(locale, "{n, selectordinal, =1 {#} one {#} other {#}}"),
            vec![unknown((26, 34)), unknown((34, 43))],
            "{locale}"
        );
    }
}

#[test]
fn other_expressions_are_not_checked() {
    assert_eq!(
        validate(
            "xx",
            "{n, plural, one {#} other {#}} {k, select, a {A} other {B}}"
        ),
        vec![]
    );
}
