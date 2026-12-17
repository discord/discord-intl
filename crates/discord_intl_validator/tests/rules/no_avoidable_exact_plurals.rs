use crate::harness;
use discord_intl_validator::validators::NoAvoidableExactPlurals;
use discord_intl_validator::{apply_fixes, DiagnosticName, ValueDiagnostic};

fn validate(content: &str, locale: &str) -> Vec<ValueDiagnostic> {
    let message = harness::define_single_message("MESSAGE_KEY", content);
    harness::validate_with(&message, NoAvoidableExactPlurals::new(locale.into())).unwrap_or(vec![])
}

macro_rules! assert_has_diagnostic {
    ($diagnostics:expr, $span:tt) => {{
        let diagnostics = &$diagnostics;
        let name = DiagnosticName::NoAvoidableExactPlurals;
        let span = $span;
        assert_eq!(
            harness::has_matching_diagnostic(diagnostics, name, span),
            true,
            "Did not find matching diagnostic {name}({span:?}) in {diagnostics:#?}"
        );
    }};
}

#[test]
fn valid_plural() {
    assert_eq!(
        validate("{count, plural, one {# item} other {# items}}", "en-US").len(),
        0
    );
}

#[test]
fn selectordinal() {
    // Ordinals are not used for the same kind of pluralization, so it's not checked.
    let diagnostics = validate(
        "{count, selectordinal, =1 {1st} other {{count}nd}}",
        "en-US",
    );
    assert_eq!(diagnostics.len(), 0);
}

#[test]
fn select_is_not_plural() {
    let diagnostics = validate("{count, select, =1 {1 item}}", "en-US");
    assert_eq!(diagnostics.len(), 0);
}

#[test]
fn no_suggestion_on_few_selectors() {
    let diagnostics = validate("{count, plural, =0 {foo} =2 {bar}  other {bbb}}", "en-US");
    assert_eq!(diagnostics.len(), 0);
}

#[test]
fn suggest_select_on_many_exact_selectors() {
    let diagnostics = validate(
        "{count, plural, =1 {foo} =2 {bar} =3 {baz} =4 {aaa} other {bbb}}",
        "en-US",
    );
    assert_eq!(diagnostics.len(), 1);
    assert!(diagnostics[0]
        .description
        .starts_with("Too many exact selectors in this plural"));
    assert!(!diagnostics[0].fixes.is_empty());
}

#[test]
fn no_suggest_refactor_on_many_mixed_selectors() {
    // The `few` selector here prevents suggesting a `select` autofix, but still shows a diagnostic.
    let diagnostics = validate(
        "{count, plural, =1 {foo} =2 {bar} =3 {baz} =4 {aaa} few {bbb} other {ccc}}",
        "en-US",
    );
    assert_eq!(diagnostics.len(), 1);
    assert!(diagnostics[0]
        .description
        .starts_with("Too many exact selectors in this plural"));
    assert!(diagnostics[0].fixes.is_empty());
}

#[test]
fn no_suggest_refactor_on_selectors_with_pound() {
    // The `few` selector here prevents suggesting a `select` autofix, but still shows a diagnostic.
    let diagnostics = validate(
        "{count, plural, =1 {#} =2 {bar} =3 {baz} =4 {aaa} few {bbb} other {ccc}}",
        "en-US",
    );
    assert_eq!(diagnostics.len(), 1);
    assert!(diagnostics[0]
        .description
        .starts_with("Too many exact selectors in this plural"));
    assert!(diagnostics[0].fixes.is_empty());
}

#[test]
fn valid_exact_zero() {
    let diagnostics = validate("{count, plural, =0 {No items} other {# items}}", "en-US");
    assert_eq!(diagnostics.len(), 0);
}

#[test]
fn valid_exact_one() {
    assert_eq!(
        validate(
            "{count, plural, =1 {Only 1 item left!} other {# items}}",
            "en-US"
        )
        .len(),
        0
    );
}

#[test]
fn leading_exact_one() {
    let diagnostics = validate("{count, plural, =1 {1 second} other {# seconds}}", "en-US");
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (16, 18));
}

#[test]
fn leading_exact_zero() {
    let diagnostics = validate("{count, plural, =0 {0 second} other {# seconds}}", "ar");
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (16, 18));
}

#[test]
fn multiple_matches() {
    let diagnostics = validate(
        "{count, plural, =0 {0 second} =1 {1 second} other {# seconds}}",
        "ar",
    );
    assert_eq!(diagnostics.len(), 2);
    assert_has_diagnostic!(diagnostics, (16, 18));
    assert_has_diagnostic!(diagnostics, (30, 32));
}

#[test]
fn exact_zero_value() {
    let diagnostics = validate(
        "{count, plural, zero {0 seconds} one {# second} other {# seconds}}",
        "en-US",
    );
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (22, 23));
}

#[test]
fn exact_one_value() {
    let diagnostics = validate("{count, plural, one {1 second} other {# seconds}}", "en-US");
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (21, 22));
}

#[test]
fn preserves_trivia() {
    let diagnostics = validate(
        "{count, plural, one {   1  {unit} second} other {# seconds}}",
        "en-US",
    );
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (24, 25));
}

#[test]
fn mismatched_exact_one_zero() {
    let diagnostics = validate("{count, plural, =0 {1 second} =1 {0 second}}", "en-US");
    assert_eq!(diagnostics.len(), 0);
}

#[test]
fn negative_selector() {
    let diagnostics = validate(
        "{count, plural, =-1 {invalid value} other {some items}}",
        "en-US",
    );
    assert_eq!(diagnostics.len(), 0);
}

#[test]
fn higher_selector() {
    let diagnostics = validate(
        "{count, plural, =2 {2 large number} other {some items}}",
        "en-US",
    );
    assert_eq!(diagnostics.len(), 0);
}

#[test]
fn pound_in_exact_zero() {
    let diagnostics = validate("{count, plural, =0 { # item} other {some items}}", "ar");
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (16, 18));
}

#[test]
fn pound_in_exact_one() {
    let diagnostics = validate("{count, plural, =1 { # item} other {some items}}", "en-US");
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (16, 18));
}

#[test]
fn exact_one_with_no_literal() {
    let diagnostics = validate("{count, plural, =1 {an item} other {some items}}", "en-US");
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (16, 18));
}

/// Locales that don't support `zero` or `one` as plural selectors obviously cannot require their
/// usage when they don't exist. These tests cover the general cases of locales with different
/// ordinal selector options and ensure that the validator does not attempt to report them.
mod locale_specific {
    use super::*;

    #[test]
    fn no_zero_option() {
        let diagnostics = validate("{count, plural, =0 {# items} other {# items}}", "ar");
        assert_eq!(diagnostics.len(), 1);
        let diagnostics = validate("{count, plural, =0 {# items} other {# items}}", "ja");
        assert_eq!(diagnostics.len(), 0);
    }

    #[test]
    fn no_one_option() {
        let diagnostics = validate("{count, plural, =1 {# item} other {# items}}", "en-US");
        assert_eq!(diagnostics.len(), 1);
        let diagnostics = validate("{count, plural, =1 {# item} other {# items}}", "ja");
        assert_eq!(diagnostics.len(), 0);
    }
}

#[test]
fn nested_plurals_are_visited_once() {
    let depth = 24;
    let input = format!(
        "{}item{}",
        "{count, plural, =1 {1 item ".repeat(depth),
        "} other {# items}}".repeat(depth)
    );
    let start = std::time::Instant::now();
    let diagnostics = validate(&input, "en-US");
    assert_eq!(diagnostics.len(), depth);
    let spans = diagnostics
        .iter()
        .map(|d| d.span)
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(spans.len(), depth);
    assert!(start.elapsed() < std::time::Duration::from_secs(2));
}

#[test]
fn literal_must_be_a_whole_number() {
    let fixed = |content: &str| {
        validate(content, "en-US")
            .iter()
            .map(|diagnostic| apply_fixes(content, &diagnostic.fixes))
            .collect::<Vec<_>>()
    };

    assert_eq!(
        fixed("{n, plural, one {1 item} other {# items}}"),
        vec!["{n, plural, one {# item} other {# items}}"]
    );
    assert_eq!(
        fixed("{n, plural, one {1} other {# items}}"),
        vec!["{n, plural, one {#} other {# items}}"]
    );
    assert_eq!(
        fixed("{n, plural, =1 {1, maybe} other {# items}}"),
        vec!["{n, plural, one {#, maybe} other {# items}}"]
    );
    for content in [
        "{n, plural, one {10 items} other {# items}}",
        "{n, plural, one {1.5 items} other {# items}}",
        "{n, plural, one {1,000 items} other {# items}}",
        "{n, plural, =1 {10 items} other {# items}}",
    ] {
        assert_eq!(validate(content, "en-US").len(), 0, "{content}");
    }
}
