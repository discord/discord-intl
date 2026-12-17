use crate::harness;
use discord_intl_validator::validators::NoUnescapedIcuBraces;
use discord_intl_validator::{validate_translation_value, DiagnosticName, ValueDiagnostic};

fn validate(content: &str) -> Vec<ValueDiagnostic> {
    let message = harness::raw_message(content);
    harness::validate_with(&message, NoUnescapedIcuBraces::new("en-US".into())).unwrap_or(vec![])
}

fn spans(content: &str) -> Vec<(usize, usize)> {
    let diagnostics = validate(content);
    assert!(diagnostics
        .iter()
        .all(|d| d.name == DiagnosticName::NoUnescapedIcuBraces));
    diagnostics.iter().map(|d| d.span.unwrap()).collect()
}

#[test]
fn parsed_and_escaped_braces_are_allowed() {
    for content in [
        "Hello {name}",
        r"Literal \{name\}",
        "`{literal}` {name}",
        "Type `{` to start",
        "{n, plural, one {one} other {{name}}}",
        "{n, plural, one {Use `/a`} other {Use `/b`}}",
        "{n, plural, one {:(} other {:)} }",
        "Paragraph\n\n{n, plural,\n one {one}\n other {many}}",
        "!!{name}!!",
        "$[open](handler)",
    ] {
        assert_eq!(spans(content), vec![], "{content:?}");
    }
}

#[test]
fn braces_of_expressions_that_fail_to_parse_are_reported() {
    assert_eq!(spans("{name"), vec![(0, 1)]);
    assert_eq!(spans("{name, unknown}"), vec![(0, 1), (14, 15)]);
    assert_eq!(spans("a } b"), vec![(2, 3)]);
    assert_eq!(
        spans("{n, select, other !!{name}!!}"),
        vec![(0, 1), (28, 29)]
    );
    let description = &validate("{name")[0].description;
    assert_eq!(
        description,
        "Unparsed ICU delimiter; escape literal braces with a backslash"
    );
}

#[test]
fn braces_inside_nested_values_are_reported() {
    let mut malformed = "{n, plural, other {".repeat(3);
    malformed.push_str("{x, unknown}");
    malformed.push_str(&"}}".repeat(3));
    assert!(!spans(&malformed).is_empty());
}

#[test]
fn translation_value_includes_the_rule() {
    let message = harness::raw_message("{name");
    assert_eq!(
        harness::summarize(&validate_translation_value(&message, "fr")),
        vec![(
            DiagnosticName::NoUnescapedIcuBraces,
            (0, 1),
            "Unparsed ICU delimiter; escape literal braces with a backslash".into()
        )]
    );
}
