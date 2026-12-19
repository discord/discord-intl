use crate::harness;
use discord_intl_database_core::{key_symbol, Message, MessageMeta};
use discord_intl_validator::{
    compare_message_values, validate_message, validate_message_variables, DiagnosticName,
};

fn message(source: &str, translations: &[(&str, &str)]) -> Message {
    let mut message = Message::from_definition(
        key_symbol("MESSAGE_KEY"),
        harness::raw_message(source),
        key_symbol("en-US"),
        MessageMeta::default(),
    );
    for (locale, translation) in translations {
        message.set_translation(key_symbol(locale), harness::raw_message(translation));
    }
    message
}

fn summarize(message: &Message) -> Vec<(String, DiagnosticName, String, String)> {
    validate_message_variables(message)
        .into_iter()
        .map(|diagnostic| {
            (
                diagnostic.locale.as_str().to_owned(),
                diagnostic.name,
                diagnostic.category.as_str().to_owned(),
                diagnostic.description,
            )
        })
        .collect()
}

#[test]
fn translations_without_any_source_variable_are_reported_once() {
    assert_eq!(
        summarize(&message(
            "{second} and {first} of {n, plural, other {#}}",
            &[("fr", "aucun")]
        )),
        vec![(
            "fr".into(),
            DiagnosticName::NoMissingSourceVariables,
            "suspicious".into(),
            "Source message includes visible variables missing in this translation: first, n, second"
                .into()
        )]
    );
}

#[test]
fn translations_with_variables_the_source_lacks_are_reported_once() {
    assert_eq!(
        summarize(&message("none", &[("fr", "{b} {a}")])),
        vec![(
            "fr".into(),
            DiagnosticName::NoExtraTranslationVariables,
            "suspicious".into(),
            "Translation includes visible variables that the source message does not: a, b".into()
        )]
    );
}

#[test]
fn partly_matching_variables_are_left_to_the_comparison() {
    let source = "{a} {b}";
    let translation = "{a} {c}";
    assert_eq!(summarize(&message(source, &[("fr", translation)])), vec![]);
    assert_eq!(
        compare_message_values(
            &harness::raw_message(source),
            &harness::raw_message(translation)
        )
        .into_iter()
        .map(|diagnostic| (diagnostic.name, diagnostic.category.as_str().to_owned()))
        .collect::<Vec<_>>(),
        vec![
            (
                DiagnosticName::NoMissingSourceVariables,
                "suspicious".into()
            ),
            (
                DiagnosticName::NoExtraTranslationVariables,
                "suspicious".into()
            ),
        ]
    );
}

#[test]
fn type_mismatches_are_the_comparison_findings() {
    let source = "{n} {when, date}";
    let translation = "{n, number} {when, number}";
    let compared = compare_message_values(
        &harness::raw_message(source),
        &harness::raw_message(translation),
    )
    .into_iter()
    .filter(|diagnostic| diagnostic.name == DiagnosticName::NoVariableTypeMismatches)
    .map(|diagnostic| {
        (
            "fr".to_owned(),
            diagnostic.name,
            "suspicious".to_owned(),
            diagnostic.description,
        )
    })
    .collect::<Vec<_>>();
    assert_eq!(compared.len(), 2);
    assert_eq!(
        summarize(&message(source, &[("fr", translation)])),
        compared
    );
}

#[test]
fn hook_and_handler_changes_are_type_mismatches() {
    for (source, translation) in [
        ("$[text](n)", "[text](n)"),
        ("[text](n)", "$[text](n)"),
        ("{n, number}", "$[text](n)"),
    ] {
        assert_eq!(
            summarize(&message(source, &[("fr", translation)])),
            vec![(
                "fr".to_owned(),
                DiagnosticName::NoVariableTypeMismatches,
                "suspicious".to_owned(),
                "Variable 'n' has a mismatched type between the source and translation".to_owned()
            )],
            "{source} -> {translation}"
        );
    }
}

fn type_mismatches(source: &str, translation: &str) -> usize {
    summarize(&message(source, &[("fr", translation)]))
        .into_iter()
        .filter(|(_, name, ..)| *name == DiagnosticName::NoVariableTypeMismatches)
        .count()
}

#[test]
fn select_type_changes_are_type_mismatches() {
    for (source, translation, expected) in [
        ("{kind, select, a {A} other {B}}", "{kind, number}", 1),
        ("{n, number}", "{n, select, a {x} other {y}}", 1),
        (
            "{n, plural, one {#} other {#}}",
            "{n, select, male {x} other {y}}",
            1,
        ),
        ("{n, select, 1 {x} other {y}}", "{n, date}", 1),
        ("{n, select, a {x} other {y}} {n}", "{n, number}", 1),
        (
            "{n, select, a {x} other {y}} {n}",
            "{n, select, a {x} other {y}} {n, number}",
            1,
        ),
        ("{n, select, 1 {x} other {y}}", "{n, number}", 0),
        ("{n, select, a {x} other {y}} {n}", "{n}", 0),
        (
            "{n, select, a {x} other {y}}",
            "{n, select, b {x} other {y}}",
            0,
        ),
    ] {
        assert_eq!(
            type_mismatches(source, translation),
            expected,
            "{source} -> {translation}"
        );
    }
}

#[test]
fn translations_of_a_source_without_a_value_are_compared_with_no_variables() {
    let mut message = message("{n}", &[("fr", "{n}"), ("de", "aucun")]);
    message.remove_translation(key_symbol("en-US"));
    let found = summarize(&message)
        .into_iter()
        .map(|(locale, name, _, description)| (locale, name, description))
        .collect::<Vec<_>>();
    assert_eq!(
        found,
        vec![(
            "fr".to_owned(),
            DiagnosticName::NoExtraTranslationVariables,
            "Translation includes visible variables that the source message does not: n".to_owned()
        )]
    );
}

#[test]
fn findings_are_reported_for_each_translation_but_not_the_source() {
    let message = message(
        "{n}",
        &[("en-US", "{n}"), ("fr", "aucun"), ("de", "{n, date}")],
    );
    let mut found = summarize(&message)
        .into_iter()
        .map(|(locale, name, ..)| (locale, name))
        .collect::<Vec<_>>();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        found,
        vec![
            ("de".into(), DiagnosticName::NoVariableTypeMismatches),
            ("fr".into(), DiagnosticName::NoMissingSourceVariables),
        ]
    );
    let all = validate_message(&message);
    for (locale, name) in found {
        assert!(all
            .iter()
            .any(|diagnostic| diagnostic.locale.as_str() == locale && diagnostic.name == name));
    }
}
