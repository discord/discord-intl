use super::{diagnostic, ComparisonDiagnostic};
use crate::diagnostic::DiagnosticName;
use crate::util::visitors::hooks_and_links::hooks_and_links;
use discord_intl_database_core::MessageValue;

/// `NoDroppedHooksOrLinks`: reports each hook name and link destination of the source that the
/// translation does not keep.
pub(super) fn no_dropped_hooks_or_links(
    source: &MessageValue,
    translation: &MessageValue,
    diagnostics: &mut Vec<ComparisonDiagnostic>,
) {
    let translation_targets = hooks_and_links(translation);
    for ((kind, raw), span) in hooks_and_links(source) {
        if !translation_targets.contains_key(&(kind.clone(), raw.clone())) {
            diagnostics.push(diagnostic(
                DiagnosticName::NoDroppedHooksOrLinks,
                format!("Translation must preserve {kind} {raw}"),
                Some(span),
                None,
            ));
        }
    }
}

/// `NoUnknownHooksOrLinks`: reports each hook name and link destination of the translation that
/// the source does not have.
pub(super) fn no_unknown_hooks_or_links(
    source: &MessageValue,
    translation: &MessageValue,
    diagnostics: &mut Vec<ComparisonDiagnostic>,
) {
    let source_targets = hooks_and_links(source);
    for ((kind, raw), span) in hooks_and_links(translation) {
        if !source_targets.contains_key(&(kind.clone(), raw.clone())) {
            diagnostics.push(diagnostic(
                DiagnosticName::NoUnknownHooksOrLinks,
                format!("Translation introduces {kind} {raw}"),
                None,
                Some(span),
            ));
        }
    }
}
