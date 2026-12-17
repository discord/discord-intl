use crate::harness;
use discord_intl_validator::validators::NoMissingSelectOrdinalOther;
use discord_intl_validator::{DiagnosticName, TextRange};

fn validate(content: &str) -> Vec<(DiagnosticName, TextRange, String)> {
    let message = harness::raw_message(content);
    harness::summarize(
        &harness::validate_with(&message, NoMissingSelectOrdinalOther::new("en-US".into()))
            .unwrap_or(vec![]),
    )
}

fn missing_other(span: TextRange) -> (DiagnosticName, TextRange, String) {
    (
        DiagnosticName::NoMissingSelectOrdinalOther,
        span,
        "Selectordinal expressions require an other arm".into(),
    )
}

#[test]
fn selectordinals_with_an_other_arm_are_allowed() {
    assert_eq!(
        validate("{n, selectordinal, one {#st} other {#th}}"),
        vec![]
    );
}

#[test]
fn selectordinals_without_an_other_arm_are_reported() {
    assert_eq!(
        validate("é😀 {n, selectordinal, one {#st}}"),
        vec![missing_other((8, 35))]
    );
    assert_eq!(
        validate("{n, selectordinal, one {#st}}"),
        vec![missing_other((1, 28))]
    );
}

#[test]
fn selects_can_be_a_closed_set() {
    assert_eq!(validate("{kind, select, a {A} b {B}}"), vec![]);
}

#[test]
fn plurals_are_left_to_the_plural_rule() {
    assert_eq!(validate("{n, plural, one {#}}"), vec![]);
}

#[test]
fn nested_selectordinals_are_checked_on_their_own() {
    assert_eq!(
        validate("{a, select, x {{n, selectordinal, one {#st}}} other {O}}"),
        vec![missing_other((16, 43))]
    );
    assert_eq!(
        validate("{n, selectordinal, one {{a, select, x {X} other {O}}}}"),
        vec![missing_other((1, 53))]
    );
}
