use crate::harness;
use discord_intl_validator::validators::NoRepeatedSelectOptions;
use discord_intl_validator::{DiagnosticName, TextRange};

fn validate(content: &str) -> Vec<(DiagnosticName, TextRange, String)> {
    let message = harness::raw_message(content);
    harness::summarize(
        &harness::validate_with(&message, NoRepeatedSelectOptions::new("en-US".into()))
            .unwrap_or(vec![]),
    )
}

fn duplicate(span: TextRange, selector: &str) -> (DiagnosticName, TextRange, String) {
    (
        DiagnosticName::NoRepeatedSelectOptions,
        span,
        format!("Duplicate selector {selector}"),
    )
}

#[test]
fn distinct_selectors_are_allowed() {
    assert_eq!(validate("{kind, select, a {A} b {B} other {C}}"), vec![]);
}

#[test]
fn earlier_repeated_selectors_are_reported() {
    assert_eq!(
        validate("é😀 {kind, select, a {A} a {B} other {C}}"),
        vec![duplicate((22, 28), "a")]
    );
    assert_eq!(
        validate("{kind, select, other {A} a {B} other {C} other {D}}"),
        vec![duplicate((15, 25), "other"), duplicate((31, 41), "other")]
    );
    assert_eq!(
        validate("{n, selectordinal, one {#st} one {#} other {#th}}"),
        vec![duplicate((19, 29), "one")]
    );
}

#[test]
fn plurals_are_left_to_the_plural_rule() {
    assert_eq!(validate("{n, plural, one {a} one {b} other {c}}"), vec![]);
}
