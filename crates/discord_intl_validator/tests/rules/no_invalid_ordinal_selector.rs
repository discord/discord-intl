use crate::harness;
use discord_intl_validator::validators::NoInvalidOrdinalSelector;
use discord_intl_validator::{DiagnosticName, TextRange};

fn validate(locale: &str, content: &str) -> Vec<(DiagnosticName, TextRange, String)> {
    let message = harness::raw_message(content);
    harness::summarize(
        &harness::validate_with(&message, NoInvalidOrdinalSelector::new(locale.into()))
            .unwrap_or(vec![]),
    )
}

fn invalid(span: TextRange) -> (DiagnosticName, TextRange, String) {
    (
        DiagnosticName::NoInvalidOrdinalSelector,
        span,
        "Invalid ordinal selector for the locale".into(),
    )
}

#[test]
fn ordinal_categories_of_the_locale_are_allowed() {
    assert_eq!(
        validate(
            "en-US",
            "{n, selectordinal, one {#st} two {#nd} few {#rd} other {#th}}"
        ),
        vec![]
    );
    assert_eq!(
        validate("fr", "{n, selectordinal, one {#er} other {#e}}"),
        vec![]
    );
}

#[test]
fn other_categories_are_reported() {
    assert_eq!(
        validate("en-US", "{n, selectordinal, many {#} =2 {#} other {#th}}"),
        vec![invalid((19, 28))]
    );
    assert_eq!(
        validate("fr", "{n, selectordinal, few {#} other {#e}}"),
        vec![invalid((19, 27))]
    );
}

#[test]
fn only_canonical_exact_selectors_skip_the_locale_check() {
    assert_eq!(
        validate(
            "en-US",
            "{n, selectordinal, =0 {#} =-1 {#} =00 {#} =01 {#} other {#}}"
        ),
        vec![invalid((34, 42)), invalid((42, 50))]
    );
}

#[test]
fn cardinal_plurals_are_not_checked() {
    assert_eq!(validate("en-US", "{n, plural, many {#} other {#}}"), vec![]);
}
