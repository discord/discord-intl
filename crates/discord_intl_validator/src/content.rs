use discord_intl_database_core::{key_symbol, KeySymbol, MessageValue};
use discord_intl_markdown::{Budget, BudgetExceeded};

use crate::budget;
use crate::diagnostic::ValueDiagnostic;
use crate::validators;
use crate::validators::validator::Validator;

macro_rules! run_validator {
    ($name:ident, $locale:ident, $message:ident, $diagnostics:ident) => {{
        // Each rule walks the message at least once. Work beyond that is charged by the rule.
        if !budget::charge(1 + $message.raw.len()) {
            return $diagnostics;
        }
        let mut validator = validators::$name::new($locale);
        if let Some(result) = validator.validate_raw($message) {
            $diagnostics.extend(result);
        }
        if let Some(result) = validator.validate_cst($message) {
            $diagnostics.extend(result);
        }
    }};
}

/// Validate `message` with the plural, whitespace and variable syntax rules.
///
/// `locale` is the BCP-47 tag of the locale the message is written in. Its plural rules are found
/// as described in [crate::plural_rules_locales].
pub fn validate_message_value(message: &MessageValue, locale: KeySymbol) -> Vec<ValueDiagnostic> {
    let mut diagnostics: Vec<ValueDiagnostic> = vec![];
    run_validator!(NoAvoidableExactPlurals, locale, message, diagnostics);
    run_validator!(NoInvalidPluralSelector, locale, message, diagnostics);
    run_validator!(NoNonExhaustivePlurals, locale, message, diagnostics);
    run_validator!(NoMissingPluralOther, locale, message, diagnostics);
    run_validator!(NoRepeatedPluralNames, locale, message, diagnostics);
    run_validator!(NoRepeatedPluralOptions, locale, message, diagnostics);
    run_validator!(NoTrimmableWhitespace, locale, message, diagnostics);
    run_validator!(NoUnicodeVariableNames, locale, message, diagnostics);
    run_validator!(NoUnnecessaryPlural, locale, message, diagnostics);
    run_validator!(NoUnsafeVariableSyntax, locale, message, diagnostics);
    run_validator!(NoStraightQuotes, locale, message, diagnostics);

    diagnostics
}

/// Validate `message` with the stricter correctness rules, such as braces that fail to parse as
/// ICU. These rules are not part of [validate_message_value], but [crate::validate_message] runs
/// both.
///
/// `locale` is the BCP-47 tag of the locale the message is written in. Its plural rules are found
/// as described in [crate::plural_rules_locales]. Diagnostics are returned grouped by rule, in a stable order.
pub fn validate_translation_value(message: &MessageValue, locale: &str) -> Vec<ValueDiagnostic> {
    let locale = key_symbol(locale);
    let mut diagnostics: Vec<ValueDiagnostic> = vec![];
    run_validator!(NoUnescapedIcuBraces, locale, message, diagnostics);
    run_validator!(NoMissingSelectOrdinalOther, locale, message, diagnostics);
    run_validator!(NoRepeatedSelectOptions, locale, message, diagnostics);
    run_validator!(NoInvalidOrdinalSelector, locale, message, diagnostics);
    run_validator!(NoUnknownOrdinalLocale, locale, message, diagnostics);
    run_validator!(NoNonCanonicalExactSelectors, locale, message, diagnostics);

    diagnostics
}

/// Validate `message` the same way as [validate_message_value], spending steps from `budget`.
///
/// Returns [BudgetExceeded] instead of diagnostics when the rules need more steps than remain, or
/// when the syntax tree of `message` is deeper than the budget's maximum depth.
pub fn validate_message_value_with_budget(
    message: &MessageValue,
    locale: KeySymbol,
    budget: &Budget,
) -> Result<Vec<ValueDiagnostic>, BudgetExceeded> {
    budget::run(budget, &[message], || {
        validate_message_value(message, locale)
    })
}

/// Validate `message` the same way as [validate_translation_value], spending steps from `budget`.
///
/// Returns [BudgetExceeded] instead of diagnostics when the rules need more steps than remain, or
/// when the syntax tree of `message` is deeper than the budget's maximum depth.
pub fn validate_translation_value_with_budget(
    message: &MessageValue,
    locale: &str,
    budget: &Budget,
) -> Result<Vec<ValueDiagnostic>, BudgetExceeded> {
    budget::run(budget, &[message], || {
        validate_translation_value(message, locale)
    })
}
