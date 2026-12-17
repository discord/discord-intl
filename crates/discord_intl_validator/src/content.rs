use discord_intl_database_core::{key_symbol, KeySymbol, MessageValue};

use crate::diagnostic::ValueDiagnostic;
use crate::validators;
use crate::validators::validator::Validator;

macro_rules! run_validator {
    ($name:ident, $locale:ident, $message:ident, $diagnostics:ident) => {{
        let mut validator = validators::$name::new($locale);
        if let Some(result) = validator.validate_raw($message) {
            $diagnostics.extend(result);
        }
        if let Some(result) = validator.validate_cst($message) {
            $diagnostics.extend(result);
        }
    }};
}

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

    diagnostics
}

/// Validate `message` with the stricter correctness rules for content that is checked before it
/// ships as a translation, such as braces that fail to parse as ICU. These rules are not part of
/// [validate_message_value].
///
/// `locale` is the locale the message is written in, used as given to look up plural rules.
/// Diagnostics are returned grouped by rule, in a stable order.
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
