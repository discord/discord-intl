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

/// The rules that compare the variables of the two messages.
const VARIABLE_RULES: &[ComparisonRule] = &[
    variables::no_missing_source_variables,
    variables::no_extra_translation_variables,
    variable_types::no_variable_type_mismatches,
];

/// [VARIABLE_RULES] for comparisons that leave out [OTHER_RULES], where the type rule also has to
/// report selects, hooks and click handlers that change.
const VARIABLE_ONLY_RULES: &[ComparisonRule] = &[
    variables::no_missing_source_variables,
    variables::no_extra_translation_variables,
    variable_types::no_variable_type_mismatches_alone,
];

const OTHER_RULES: &[ComparisonRule] = &[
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
/// Missing, extra and mistyped variables are classified as suspicious, since a translation can
/// differ from its source in these ways on purpose or by being out of date. The other findings
/// are classified as correctness problems. Diagnostics are returned grouped by rule, in a stable
/// order.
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
    run(
        VARIABLE_RULES.iter().chain(OTHER_RULES),
        source,
        translation,
    )
}

/// Compare only the variables of `translation` and its `source` message, the same way as
/// [compare_message_values], except that changed selects, hooks and click handlers are reported as
/// type mismatches.
pub(crate) fn compare_variables(
    source: &MessageValue,
    translation: &MessageValue,
) -> Vec<ComparisonDiagnostic> {
    run(VARIABLE_ONLY_RULES.iter(), source, translation)
}

fn run<'a>(
    rules: impl Iterator<Item = &'a ComparisonRule>,
    source: &MessageValue,
    translation: &MessageValue,
) -> Vec<ComparisonDiagnostic> {
    let mut diagnostics = vec![];
    for rule in rules {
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
