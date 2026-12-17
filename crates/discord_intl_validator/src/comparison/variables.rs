use super::{diagnostic, ComparisonDiagnostic};
use crate::diagnostic::{DiagnosticName, TextRange};
use discord_intl_database_core::{key_symbol, MessageValue};
use std::collections::BTreeSet;

/// `NoDroppedSourceVariables`: reports each visible variable of the source that the translation
/// does not read, by name.
pub(super) fn no_dropped_source_variables(
    source: &MessageValue,
    translation: &MessageValue,
    diagnostics: &mut Vec<ComparisonDiagnostic>,
) {
    let translation_names = visible_names(translation);
    for name in visible_names(source).difference(&translation_names) {
        diagnostics.push(diagnostic(
            DiagnosticName::NoDroppedSourceVariables,
            format!("Translation is missing argument {name}"),
            Some(variable_span(source, name)),
            None,
        ));
    }
}

/// `NoUnknownTranslationVariables`: reports each visible variable of the translation that the
/// source does not read, by name.
pub(super) fn no_unknown_translation_variables(
    source: &MessageValue,
    translation: &MessageValue,
    diagnostics: &mut Vec<ComparisonDiagnostic>,
) {
    let source_names = visible_names(source);
    for name in visible_names(translation).difference(&source_names) {
        diagnostics.push(diagnostic(
            DiagnosticName::NoUnknownTranslationVariables,
            format!("Translation introduces argument {name}"),
            None,
            Some(variable_span(translation, name)),
        ));
    }
}

fn visible_names(value: &MessageValue) -> BTreeSet<String> {
    value
        .variables
        .visible_variable_names()
        .iter()
        .map(|name| name.as_str().to_owned())
        .collect()
}

/// The span of the first use of `name` that has one, or an empty span at the start of the message.
fn variable_span(value: &MessageValue, name: &str) -> TextRange {
    value
        .variables
        .get(&key_symbol(name))
        .and_then(|instances| instances.iter().find_map(|instance| instance.span.clone()))
        .filter(|range| value.raw.get(range.clone()).is_some())
        .map_or((0, 0), |range| (range.start, range.end))
}
