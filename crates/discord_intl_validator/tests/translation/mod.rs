use crate::harness;
use discord_intl_database_core::{key_symbol, Message, MessageMeta};
use discord_intl_validator::{
    validate_message, validate_translation_value, DiagnosticName, TextRange,
};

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

#[test]
fn validate_message_includes_the_rules_for_each_locale() {
    let key = "MESSAGE_KEY";
    let content = "{n, selectordinal, few {#} other {#}}";
    let mut message = Message::from_definition(
        key_symbol(key),
        harness::define_single_message(key, content),
        key_symbol("en-US"),
        MessageMeta::default(),
    );
    message.set_translation(
        key_symbol("fr"),
        harness::define_single_message(key, content),
    );
    let reported: Vec<_> = validate_message(&message)
        .into_iter()
        .filter(|d| d.name == DiagnosticName::NoInvalidOrdinalSelector)
        .map(|d| d.locale.to_string())
        .collect();
    assert_eq!(reported, vec!["fr"]);
}
