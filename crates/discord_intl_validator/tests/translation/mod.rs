use crate::harness;
use discord_intl_validator::{validate_translation_value, DiagnosticName, TextRange};

fn validate(locale: &str, content: &str) -> Vec<(DiagnosticName, TextRange, String)> {
    harness::summarize(&validate_translation_value(
        &harness::raw_message(content),
        locale,
    ))
}

#[test]
fn diagnostics_are_grouped_by_rule_in_source_order() {
    assert_eq!(
        validate(
            "en-US",
            "{n, selectordinal, =00 {a} =00 {b {d, date, ::y}}} {x, number, percent} {"
        ),
        vec![
            (
                DiagnosticName::NoUnescapedIcuBraces,
                (72, 73),
                "Unparsed ICU delimiter; escape literal braces with a backslash".into()
            ),
            (
                DiagnosticName::NoMissingSelectOrdinalOther,
                (1, 49),
                "Selectordinal expressions require an other arm".into()
            ),
            (
                DiagnosticName::NoRepeatedSelectOptions,
                (19, 27),
                "Duplicate selector =00".into()
            ),
            (
                DiagnosticName::NoInvalidOrdinalSelector,
                (19, 27),
                "Invalid ordinal selector for the locale".into()
            ),
            (
                DiagnosticName::NoInvalidOrdinalSelector,
                (27, 49),
                "Invalid ordinal selector for the locale".into()
            ),
            (
                DiagnosticName::NoNonCanonicalExactSelectors,
                (19, 27),
                "Exact selectors require canonical signed decimal integers".into()
            ),
            (
                DiagnosticName::NoNonCanonicalExactSelectors,
                (27, 49),
                "Exact selectors require canonical signed decimal integers".into()
            ),
        ]
    );
}

#[test]
fn the_locale_is_used_as_given() {
    let content = "{n, selectordinal, few {#} other {#}}";
    assert_eq!(validate("en-US", content), vec![]);
    assert_eq!(
        validate("fr", content),
        vec![(
            DiagnosticName::NoInvalidOrdinalSelector,
            (19, 27),
            "Invalid ordinal selector for the locale".into()
        )]
    );
}
