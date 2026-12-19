extern crate core;

use std::collections::HashSet;

use discord_intl_database_core::{KeySymbolSet, Message, MessageVariableType};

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

fn variable_name_list(names: &KeySymbolSet) -> String {
    let names = names.iter().map(|name| name.as_ref()).collect::<Vec<_>>();
    names.join(", ")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum VariableTypeGroup {
    Any,
    Numeric,
    String,
    Date,
    Function,
    Handler,
}

fn variable_type_group(kind: &MessageVariableType) -> VariableTypeGroup {
    match kind {
        MessageVariableType::Any => VariableTypeGroup::Any,
        MessageVariableType::Number
        | MessageVariableType::Plural
        | MessageVariableType::NumericEnum { .. } => VariableTypeGroup::Numeric,
        MessageVariableType::Enum { .. } => VariableTypeGroup::String,
        MessageVariableType::Date | MessageVariableType::Time => VariableTypeGroup::Date,
        MessageVariableType::HookFunction | MessageVariableType::LinkFunction => {
            VariableTypeGroup::Function
        }
        MessageVariableType::HandlerFunction => VariableTypeGroup::Handler,
    }
}

/// Returns true if `translation` is a variable type that is assignable to `source`. If `translation` is
/// `Any`, then `source` is always considered assignable (i.e., the type is widening).
/// Otherwise, the types must be equal to be considered assignable.
fn is_assignable_variable_type(
    source: &VariableTypeGroup,
    translation: &VariableTypeGroup,
) -> bool {
    *translation == VariableTypeGroup::Any || source == translation
}

/// Validate the content of a message across all of its translations, returning
/// a full set of diagnostics with information about each one. Each value is
/// checked with both [validate_message_value] and [validate_translation_value].
///
/// Only normal messages can be validated, since validation implies some source
/// of truth (a definition) to check against. Undefined messages can still have
/// diagnostics presented from general errors, like invalid syntax or
/// unsupported syntax.
pub fn validate_message(message: &Message) -> Vec<MessageDiagnostic> {
    validate_message_inner(message, true)
}

/// Compare message variables without rerunning value rules or converting byte spans to UTF-16.
pub fn validate_message_variables(message: &Message) -> Vec<MessageDiagnostic> {
    validate_message_inner(message, false)
}

fn validate_message_inner(message: &Message, validate_values: bool) -> Vec<MessageDiagnostic> {
    let has_source = message.source_locale().is_some();
    let (source_visible_variables, source_variables, source_locale) =
        if let Some(source) = message.get_source_translation() {
            (
                source.variables.visible_variable_names(),
                Some(&source.variables),
                // SAFETY: If the source exists, then the locale for it must also exist.
                Some(message.source_locale().unwrap()),
            )
        } else {
            (Default::default(), None, None)
        };

    let source_variable_types: Option<Vec<_>> = source_variables.map(|vars| {
        vars.iter()
            .map(|(name, instances)| {
                let groups: HashSet<VariableTypeGroup> = instances
                    .iter()
                    .map(|inst| variable_type_group(&inst.kind))
                    .collect();
                (name, groups)
            })
            .collect()
    });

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
        if source_locale.is_some_and(|source_locale| *locale == source_locale) {
            continue;
        }

        let translation_visible_variables = translation.variables.visible_variable_names();

        // If the translation contains visible variables but the source does not, it's likely
        // unintended (the only time this should reasonably happen is when translations are
        // out-of-date, which should be fixed automatically once the translations are imported
        // again). This only applies to "visible" variables because in languages without distinct
        // plural forms (e.g., Japanese), messages that contain plural expressions in English should
        // _not_ have the same plural expressions and instead just render the number if necessary.
        // If the English form does not actually render the variable (i.e., it's invisible), then
        // the translation can generally omit the variable entirely, since it has no effect on the
        // rendered content.
        if has_source
            && translation_visible_variables.len() > 0
            && source_visible_variables.is_empty()
        {
            diagnostics.add(MessageDiagnostic {
                key: message.key(),
                file_position: translation.file_position,
                locale: locale.clone(),
                name: DiagnosticName::NoExtraTranslationVariables,
                category: DiagnosticCategory::Suspicious,
                description: format!(
                    "Translation includes visible variables that the source message does not: {variables}",
                    variables = variable_name_list(&translation_visible_variables)
                ),
                help: Some("This is okay, but likely unintentional. Check that the source message is defined as expected.".into()),
                span: None,
                fixes: vec![],
            });
        }

        if source_visible_variables.len() > 0 && translation_visible_variables.is_empty() {
            diagnostics.add(MessageDiagnostic {
                key: message.key(),
                file_position: translation.file_position,
                locale: locale.clone(),
                name: DiagnosticName::NoMissingSourceVariables,
                category: DiagnosticCategory::Suspicious,
                description: format!(
                    "Source message includes visible variables missing in this translation: {variables}",
                    variables = variable_name_list(&source_visible_variables)
                ),
                help: Some("This is okay, but likely unintentional. Check that the source message is defined as expected.".into()),
                span: None,
                fixes: vec![],
            });
        }

        if let Some(source_var_types) = &source_variable_types {
            for (name, source_groups) in source_var_types {
                if let Some(translation_instances) = translation.variables.get(name) {
                    let translation_groups: HashSet<VariableTypeGroup> = translation_instances
                        .iter()
                        .map(|inst| variable_type_group(&inst.kind))
                        .collect();

                    let all_assignable = source_groups.iter().all(|source_group| {
                        translation_groups.iter().any(|translation_group| {
                            is_assignable_variable_type(source_group, translation_group)
                        })
                    });

                    if !all_assignable {
                        diagnostics.add(MessageDiagnostic {
                            key: message.key(),
                            file_position: translation.file_position,
                            locale: locale.clone(),
                            name: DiagnosticName::NoVariableTypeMismatches,
                            category: DiagnosticCategory::Suspicious,
                            description: format!(
                                "Variable '{variable}' has a mismatched type between the source and translation",
                                variable = AsRef::<str>::as_ref(name),
                            ),
                            help: Some("The variable type in the translation should match the source message. Consider a new string or update translations to match the source.".into()),
                            span: None,
                            fixes: vec![],
                        });
                    }
                }
            }
        }
    }

    diagnostics.diagnostics
}
