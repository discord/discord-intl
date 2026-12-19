use super::ComparisonDiagnostic;
use crate::diagnostic::{DiagnosticName, TextRange};
use crate::DiagnosticCategory;
use discord_intl_database_core::{key_symbol, MessageValue};
use std::collections::BTreeSet;

/// `NoMissingSourceVariables`: reports each visible variable of the source that the translation
/// does not read, by name.
///
/// Findings are classified as suspicious: a translation can leave out a variable on purpose, such
/// as a count that a language without plural forms does not show.
pub(super) fn no_missing_source_variables(
    source: &MessageValue,
    translation: &MessageValue,
    diagnostics: &mut Vec<ComparisonDiagnostic>,
) {
    let translation_names = visible_names(translation);
    for name in visible_names(source).difference(&translation_names) {
        diagnostics.push(suspicious(
            DiagnosticName::NoMissingSourceVariables,
            format!("Translation is missing argument {name}"),
            Some(variable_span(source, name)),
            None,
        ));
    }
}

/// `NoExtraTranslationVariables`: reports each visible variable of the translation that the
/// source does not read, by name.
///
/// Findings are classified as suspicious, since the translation is usually out of date with its
/// source rather than wrong.
pub(super) fn no_extra_translation_variables(
    source: &MessageValue,
    translation: &MessageValue,
    diagnostics: &mut Vec<ComparisonDiagnostic>,
) {
    let source_names = visible_names(source);
    for name in visible_names(translation).difference(&source_names) {
        diagnostics.push(suspicious(
            DiagnosticName::NoExtraTranslationVariables,
            format!("Translation introduces argument {name}"),
            None,
            Some(variable_span(translation, name)),
        ));
    }
}

fn suspicious(
    name: DiagnosticName,
    description: String,
    source_span: Option<TextRange>,
    translation_span: Option<TextRange>,
) -> ComparisonDiagnostic {
    ComparisonDiagnostic {
        name,
        category: DiagnosticCategory::Suspicious,
        description,
        help: None,
        source_span,
        translation_span,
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
