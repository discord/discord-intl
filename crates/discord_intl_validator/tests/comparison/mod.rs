use crate::harness;
use discord_intl_validator::{compare_message_values, DiagnosticName, TextRange};

type Summary = (DiagnosticName, Option<TextRange>, Option<TextRange>, String);

fn compare(source: &str, translation: &str) -> Vec<Summary> {
    compare_message_values(
        &harness::raw_message(source),
        &harness::raw_message(translation),
    )
    .into_iter()
    .map(|diagnostic| {
        (
            diagnostic.name,
            diagnostic.source_span,
            diagnostic.translation_span,
            diagnostic.description,
        )
    })
    .collect()
}

#[test]
fn matching_translations_have_no_diagnostics() {
    for (source, translation) in [
        ("Hello {name}", "Bonjour {name}"),
        (r"Literal \{name\}", r"Littéral \{nom\}"),
        ("`{literal}` {name}", "`{littéral}` {name}"),
        ("$[open](handler)", "$[ouvrir](handler)"),
        ("[open]({url})", "[ouvrir]({url})"),
        ("{when, date, short}", "{when, date, short}"),
        ("{when, date, yyyy-MM-dd}", "{when, date, yyyy-MM-dd}"),
        ("{n, number, percent}", "{n, number, percent}"),
        (
            "{n, number} {n, number, ::y}",
            "{n, number, ::y} {n, number}",
        ),
        ("{n, number}", "{n}"),
        (
            "{n, plural, one {one} other {{name}}}",
            "{n, plural, one {un} many {beaucoup} other {{name}}}",
        ),
        (
            "{n, select, a {A} other {B}}",
            "{n, select, other {B} a {A}}",
        ),
    ] {
        assert_eq!(compare(source, translation), vec![], "{translation}");
    }
}

#[test]
fn arguments_are_compared_by_name() {
    assert_eq!(
        compare("Hello {name}", "é😀 {extra}"),
        vec![
            (
                DiagnosticName::NoDroppedSourceVariables,
                Some((7, 11)),
                None,
                "Translation is missing argument name".into()
            ),
            (
                DiagnosticName::NoUnknownTranslationVariables,
                None,
                Some((8, 13)),
                "Translation introduces argument extra".into()
            ),
        ]
    );
    assert_eq!(
        compare("{first} {second}", "")
            .into_iter()
            .map(|(name, source, _, description)| (name, source, description))
            .collect::<Vec<_>>(),
        vec![
            (
                DiagnosticName::NoDroppedSourceVariables,
                Some((1, 6)),
                "Translation is missing argument first".into()
            ),
            (
                DiagnosticName::NoDroppedSourceVariables,
                Some((9, 15)),
                "Translation is missing argument second".into()
            ),
        ]
    );
}

#[test]
fn date_and_time_styles_must_match() {
    for (source, translation) in [
        ("{when, date, short}", "{when, date}"),
        ("{when, date, short}", "{when, time, short}"),
        ("{when, time, long}", "{when, time, long} {when, time}"),
        ("{when, date, yyyy-MM-dd}", "{when, date, dd.MM.yyyy}"),
    ] {
        assert_eq!(
            compare(source, translation),
            vec![(
                DiagnosticName::NoChangedDateTimeStyles,
                None,
                None,
                "Translation must preserve date/time styles".into()
            )],
            "{translation}"
        );
    }
}

#[test]
fn explicit_number_styles_must_match() {
    assert_eq!(
        compare("é😀 {n, number, percent}", "{n, number}"),
        vec![(
            DiagnosticName::NoChangedNumberStyles,
            Some((8, 26)),
            Some((1, 10)),
            "Translation must preserve the number styles of n".into()
        )]
    );
    for (source, translation) in [
        ("{n, number, percent}", "{n}"),
        ("{n, number}", "{n, number, integer}"),
        ("{n, number, percent}", "{n, number, integer}"),
        ("{n, number, percent}", "{n, number, percent} {n, number}"),
    ] {
        assert_eq!(
            compare(source, translation)
                .into_iter()
                .map(|(name, ..)| name)
                .collect::<Vec<_>>(),
            vec![DiagnosticName::NoChangedNumberStyles],
            "{translation}"
        );
    }
}

#[test]
fn hooks_and_links_must_match() {
    assert_eq!(
        compare("é😀 $[hello](handler)", "é😀 $[bonjour](changed)"),
        vec![
            (
                DiagnosticName::NoDroppedSourceVariables,
                Some((16, 23)),
                None,
                "Translation is missing argument handler".into()
            ),
            (
                DiagnosticName::NoUnknownTranslationVariables,
                None,
                Some((18, 25)),
                "Translation introduces argument changed".into()
            ),
            (
                DiagnosticName::NoDroppedHooksOrLinks,
                Some((15, 24)),
                None,
                "Translation must preserve HOOK_NAME (handler)".into()
            ),
            (
                DiagnosticName::NoUnknownHooksOrLinks,
                None,
                Some((17, 26)),
                "Translation introduces HOOK_NAME (changed)".into()
            ),
        ]
    );
    let source = "é😀 [hello](https://discord.com)";
    let translation = "é😀 [bonjour](https://example.com)";
    let source_start = source.find("https").unwrap();
    let translation_start = translation.find("https").unwrap();
    assert_eq!(
        compare(source, translation),
        vec![
            (
                DiagnosticName::NoDroppedHooksOrLinks,
                Some((source_start, source.len() - 1)),
                None,
                "Translation must preserve STATIC_LINK_DESTINATION https://discord.com".into()
            ),
            (
                DiagnosticName::NoUnknownHooksOrLinks,
                None,
                Some((translation_start, translation.len() - 1)),
                "Translation introduces STATIC_LINK_DESTINATION https://example.com".into()
            ),
        ]
    );
}

fn changed_arms(source: Option<TextRange>, translation: Option<TextRange>) -> Summary {
    (
        DiagnosticName::NoChangedSelectArms,
        source,
        translation,
        "Translation must preserve expression type and select/exact alternatives for n".into(),
    )
}

#[test]
fn select_and_exact_alternatives_must_match() {
    assert_eq!(
        compare(
            "{n, select, a {A} other {B}}",
            "{n, select, b {A} other {B}}"
        ),
        vec![changed_arms(Some((1, 27)), None)]
    );
    assert_eq!(
        compare(
            "{n, plural, =0 {none} other {many}}",
            "{n, plural, other {plusieurs}}"
        ),
        vec![changed_arms(Some((1, 34)), None)]
    );
    assert_eq!(
        compare(
            "{n, plural, =0 {none} other {#}}",
            "{n, selectordinal, =0 {none} other {#}}"
        ),
        vec![
            changed_arms(Some((1, 31)), None),
            changed_arms(None, Some((1, 38)))
        ]
    );
    assert_eq!(
        compare("plain", "{n, select, other {B}}"),
        vec![changed_arms(None, Some((1, 21)))]
    );
}
