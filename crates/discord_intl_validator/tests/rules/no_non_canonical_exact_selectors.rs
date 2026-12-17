use crate::harness;
use discord_intl_validator::validators::NoNonCanonicalExactSelectors;
use discord_intl_validator::{DiagnosticName, TextRange};

fn validate(content: &str) -> Vec<(DiagnosticName, TextRange, String)> {
    let message = harness::raw_message(content);
    harness::summarize(
        &harness::validate_with(&message, NoNonCanonicalExactSelectors::new("en-US".into()))
            .unwrap_or(vec![]),
    )
}

fn non_canonical(span: TextRange) -> (DiagnosticName, TextRange, String) {
    (
        DiagnosticName::NoNonCanonicalExactSelectors,
        span,
        "Exact selectors require canonical signed decimal integers".into(),
    )
}

#[test]
fn canonical_integers_are_allowed() {
    for kind in ["plural", "selectordinal"] {
        for number in ["0", "1", "-1", "10", "-9223372036854775809"] {
            let content = format!("{{n, {kind}, ={number} {{#}} other {{#}}}}");
            assert_eq!(validate(&content), vec![], "{content}");
        }
    }
}

#[test]
fn other_spellings_are_reported() {
    for kind in ["plural", "selectordinal"] {
        for number in ["00", "01", "-0", "-01"] {
            let prefix = format!("{{n, {kind}, ");
            let arm = format!("={number} {{#}} ");
            let content = format!("{prefix}{arm}other {{#}}}}");
            assert_eq!(
                validate(&content),
                vec![non_canonical((prefix.len(), prefix.len() + arm.len()))],
                "{content}"
            );
        }
    }
}

#[test]
fn each_arm_is_reported_in_source_order() {
    assert_eq!(
        validate("{n, plural, =0 {zero} =00 {duplicate} =01 {one} other {other}}"),
        vec![non_canonical((22, 38)), non_canonical((38, 48))]
    );
}

#[test]
fn select_values_are_not_numbers() {
    assert_eq!(validate("{n, select, =01 {a} other {b}}"), vec![]);
}
