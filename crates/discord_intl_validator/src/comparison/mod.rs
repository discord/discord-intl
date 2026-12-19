mod hooks_and_links;
mod select_arms;
mod styles;
mod variable_types;
mod variables;

use crate::diagnostic::{DiagnosticName, TextRange};
use crate::DiagnosticCategory;
use discord_intl_database_core::MessageValue;
use discord_intl_markdown::{Budget, BudgetExceeded};

/// A difference between a source message and its translation that changes how the translation
/// can be used, located in either or both messages.
#[derive(Debug, Clone)]
pub struct ComparisonDiagnostic {
    pub name: DiagnosticName,
    pub category: DiagnosticCategory,
    pub description: String,
    pub help: Option<String>,
    pub source_span: Option<TextRange>,
    pub translation_span: Option<TextRange>,
}

/// A rule that compares a translation with its source message and reports what it finds.
type ComparisonRule = fn(&MessageValue, &MessageValue, &mut Vec<ComparisonDiagnostic>);

const RULES: &[ComparisonRule] = &[
    variables::no_dropped_source_variables,
    variables::no_unknown_translation_variables,
    variable_types::no_variable_type_mismatches,
    styles::no_changed_date_time_styles,
    styles::no_changed_number_styles,
    hooks_and_links::no_dropped_hooks_or_links,
    hooks_and_links::no_unknown_hooks_or_links,
    select_arms::no_changed_select_arms,
];

/// Compare `translation` with its `source` message, reporting arguments, argument types, date, time
/// and number styles, hooks, links and select or exact alternatives that the translation drops,
/// changes or adds.
///
/// Diagnostics are returned grouped by rule, in a stable order.
pub fn compare_message_values(
    source: &MessageValue,
    translation: &MessageValue,
) -> Vec<ComparisonDiagnostic> {
    compare(source, translation)
}

/// Compare `translation` with its `source` message the same way as [compare_message_values],
/// spending steps from `budget`.
///
/// Returns [BudgetExceeded] instead of diagnostics when the comparison needs more steps than
/// remain, or when the syntax tree of either message is deeper than the budget's maximum depth.
pub fn compare_message_values_with_budget(
    source: &MessageValue,
    translation: &MessageValue,
    budget: &Budget,
) -> Result<Vec<ComparisonDiagnostic>, BudgetExceeded> {
    crate::budget::run(budget, &[source, translation], || {
        compare(source, translation)
    })
}

fn compare(source: &MessageValue, translation: &MessageValue) -> Vec<ComparisonDiagnostic> {
    let mut diagnostics = vec![];
    for rule in RULES {
        // Each rule reads both messages at least once.
        if !crate::budget::charge(1 + source.raw.len() + translation.raw.len()) {
            break;
        }
        rule(source, translation, &mut diagnostics);
    }
    diagnostics
}

fn diagnostic(
    name: DiagnosticName,
    description: String,
    source_span: Option<TextRange>,
    translation_span: Option<TextRange>,
) -> ComparisonDiagnostic {
    ComparisonDiagnostic {
        name,
        category: DiagnosticCategory::Correctness,
        description,
        help: None,
        source_span,
        translation_span,
    }
}
