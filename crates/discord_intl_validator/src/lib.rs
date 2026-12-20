extern crate core;

use discord_intl_database_core::{KeySymbol, Message, MessageValue, VariableNameSet};

use crate::comparison::compare_variables;

pub use crate::category::DiagnosticCategory;
pub use crate::comparison::{
    compare_message_values, compare_message_values_with_budget, ComparisonDiagnostic,
};
pub use crate::content::{
    validate_message_value, validate_message_value_with_budget, validate_translation_value,
    validate_translation_value_with_budget,
};
pub use crate::diagnostic::{
    DiagnosticName, MessageDiagnostic, MessageDiagnosticsBuilder, TextRange, ValueDiagnostic,
};
pub use crate::fix::{apply_fixes, DiagnosticFix};
pub use crate::util::plural_rules::{
    get_valid_cardinal_selectors, get_valid_ordinal_selectors, plural_rules_locales,
};
pub use discord_intl_markdown::{Budget, BudgetExceeded};

mod budget;
mod category;
mod comparison;
mod content;
mod diagnostic;
mod fix;
mod macros;
mod util;
pub mod validators;

/// Validate the content of a message across all of its translations, returning
/// a full set of diagnostics with information about each one. Each value is
/// checked with both [validate_message_value] and [validate_translation_value],
/// and each translation's variables are compared with the source as described
/// in [validate_message_variables].
///
/// Only normal messages can be validated, since validation implies some source
/// of truth (a definition) to check against. Undefined messages can still have
/// diagnostics presented from general errors, like invalid syntax or
/// unsupported syntax.
pub fn validate_message(message: &Message) -> Vec<MessageDiagnostic> {
    validate_message_inner(message, true)
}

/// Compare the variables of each translation of `message` with its source using the variable
/// rules of [compare_message_values], without rerunning value rules or converting byte spans to
/// UTF-16.
///
/// Variable type mismatches are reported for each variable, including variables whose selects,
/// hooks or click handlers differ, since the select, hook and link rules of
/// [compare_message_values] do not run here. A `select` with only numeric values reads a number,
/// and any other `select` reads text. Missing and extra variables are
/// reported once per translation, listing the variables, and only when the translation shows none
/// of the variables its source shows, or shows variables when its source shows none. Translations
/// that leave out or add only some variables are not reported here, since that is often expected:
/// a language without plural forms may leave out a count that only selects a plural arm in the
/// source.
pub fn validate_message_variables(message: &Message) -> Vec<MessageDiagnostic> {
    validate_message_inner(message, false)
}

fn validate_message_inner(message: &Message, validate_values: bool) -> Vec<MessageDiagnostic> {
    let source_locale = message.source_locale();
    let source = message.get_source_translation();
    let mut diagnostics = MessageDiagnosticsBuilder::new(message.key());

    for (locale, translation) in message.translations() {
        if validate_values {
            diagnostics.extend_from_value_diagnostics(
                validate_message_value(translation, *locale),
                translation,
                *locale,
            );
            diagnostics.extend_from_value_diagnostics(
                validate_translation_value(translation, locale),
                translation,
                *locale,
            );
        }
        if source_locale.is_some_and(|source_locale| *locale != source_locale) {
            add_variable_diagnostics(&mut diagnostics, *locale, source, translation);
        }
    }

    diagnostics.diagnostics
}

fn add_variable_diagnostics(
    diagnostics: &mut MessageDiagnosticsBuilder,
    locale: KeySymbol,
    source: Option<&MessageValue>,
    translation: &MessageValue,
) {
    let translation_names = translation.variables.visible_variable_names();
    let Some(source) = source else {
        // Without its value, the source is treated as showing no variables.
        if !translation_names.is_empty() {
            add_extra_variables(diagnostics, locale, translation, &translation_names);
        }
        return;
    };
    let source_names = source.variables.visible_variable_names();
    let mut missing = false;
    let mut extra = false;
    let mut mismatches = vec![];
    for diagnostic in compare_variables(source, translation) {
        match diagnostic.name {
            DiagnosticName::NoMissingSourceVariables => missing = true,
            DiagnosticName::NoExtraTranslationVariables => extra = true,
            _ => mismatches.push(diagnostic),
        }
    }
    if extra && source_names.is_empty() {
        add_extra_variables(diagnostics, locale, translation, &translation_names);
    }
    if missing && translation_names.is_empty() {
        add_suspicious(
            diagnostics,
            locale,
            translation,
            DiagnosticName::NoMissingSourceVariables,
            format!(
                "Source message includes visible variables missing in this translation: {}",
                variable_name_list(&source_names)
            ),
            Some(UNEXPECTED_VARIABLES_HELP.into()),
        );
    }
    for diagnostic in mismatches {
        add_suspicious(
            diagnostics,
            locale,
            translation,
            diagnostic.name,
            diagnostic.description,
            diagnostic.help,
        );
    }
}

const UNEXPECTED_VARIABLES_HELP: &str =
    "This is okay, but likely unintentional. Check that the source message is defined as expected.";

fn add_extra_variables(
    diagnostics: &mut MessageDiagnosticsBuilder,
    locale: KeySymbol,
    translation: &MessageValue,
    translation_names: &VariableNameSet,
) {
    add_suspicious(
        diagnostics,
        locale,
        translation,
        DiagnosticName::NoExtraTranslationVariables,
        format!(
            "Translation includes visible variables that the source message does not: {}",
            variable_name_list(translation_names)
        ),
        Some(UNEXPECTED_VARIABLES_HELP.into()),
    );
}

fn add_suspicious(
    diagnostics: &mut MessageDiagnosticsBuilder,
    locale: KeySymbol,
    translation: &MessageValue,
    name: DiagnosticName,
    description: String,
    help: Option<String>,
) {
    diagnostics.add(MessageDiagnostic {
        key: diagnostics.key,
        file_position: translation.file_position,
        locale,
        name,
        category: DiagnosticCategory::Suspicious,
        description,
        help,
        span: None,
        fixes: vec![],
    });
}

fn variable_name_list(names: &VariableNameSet) -> String {
    let mut names = names.iter().map(|name| name.as_str()).collect::<Vec<_>>();
    names.sort_unstable();
    names.join(", ")
}
