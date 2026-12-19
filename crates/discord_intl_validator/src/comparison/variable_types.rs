use super::ComparisonDiagnostic;
use crate::diagnostic::{DiagnosticName, TextRange};
use crate::DiagnosticCategory;
use discord_intl_database_core::{MessageValue, MessageVariableInstance, MessageVariableType};
use std::collections::BTreeMap;

/// The kinds of value a variable is read as, one bit per kind. Types of the same kind take the same
/// values, so a translation may use either: `plural` and `selectordinal` take the number that `#`
/// and `number` format, and `date` and `time` format the same value.
type Kinds = u8;

const ANY: Kinds = 1 << 0;
const NUMBER: Kinds = 1 << 1;
const DATE: Kinds = 1 << 2;
const TEXT: Kinds = 1 << 3;
const HOOK: Kinds = 1 << 4;
const HANDLER: Kinds = 1 << 5;
const SELECT: Kinds = 1 << 6;

/// Kinds whose changes `NoChangedSelectArms`, `NoDroppedHooksOrLinks` and `NoUnknownHooksOrLinks`
/// report.
const REPORTED_ELSEWHERE: Kinds = HOOK | HANDLER | SELECT;

/// The kind of `kind`. With `leave_to_other_rules`, a `select` is its own kind, since
/// `NoChangedSelectArms` compares its values. Otherwise it reads a number when every value it
/// selects on is numeric, and text when not.
fn kind(kind: &MessageVariableType, leave_to_other_rules: bool) -> Kinds {
    match kind {
        MessageVariableType::Any => ANY,
        MessageVariableType::Number | MessageVariableType::Plural => NUMBER,
        MessageVariableType::Date | MessageVariableType::Time => DATE,
        MessageVariableType::HookFunction | MessageVariableType::LinkFunction => HOOK,
        MessageVariableType::HandlerFunction => HANDLER,
        _ if leave_to_other_rules => SELECT,
        MessageVariableType::Enum { .. } => TEXT,
        MessageVariableType::NumericEnum { .. } => NUMBER,
    }
}

/// `NoVariableTypeMismatches`: reports each variable that the translation reads as a kind of value
/// the source does not, such as `{n}` read as `{n, number}`, or a number read as a date.
///
/// A translation may read a variable without a type where the source gives it one, since a plain
/// placeholder accepts any value. The values of a `select` are left to `NoChangedSelectArms`, which
/// also reports a variable used in a `select` in only one of the messages, and variables whose hook
/// or click handler uses differ are left to `NoDroppedHooksOrLinks` and `NoUnknownHooksOrLinks`,
/// which report those changes.
pub(super) fn no_variable_type_mismatches(
    source: &MessageValue,
    translation: &MessageValue,
    diagnostics: &mut Vec<ComparisonDiagnostic>,
) {
    report_type_mismatches(source, translation, true, diagnostics);
}

/// `NoVariableTypeMismatches` for comparisons that do not run the select, hook and link rules:
/// the same as [no_variable_type_mismatches], but also reports variables whose selects, hooks or
/// click handlers differ.
pub(super) fn no_variable_type_mismatches_alone(
    source: &MessageValue,
    translation: &MessageValue,
    diagnostics: &mut Vec<ComparisonDiagnostic>,
) {
    report_type_mismatches(source, translation, false, diagnostics);
}

fn report_type_mismatches(
    source: &MessageValue,
    translation: &MessageValue,
    leave_to_other_rules: bool,
    diagnostics: &mut Vec<ComparisonDiagnostic>,
) {
    let source_variables = source
        .variables
        .iter()
        .map(|(name, uses)| (name.as_str(), (name, uses)))
        .collect::<BTreeMap<_, _>>();
    for (name, (symbol, source_uses)) in source_variables {
        let Some(translation_uses) = translation.variables.get(symbol) else {
            continue;
        };
        let kinds = |uses: &[MessageVariableInstance]| {
            uses.iter().fold(0, |kinds, instance| {
                kinds | kind(&instance.kind, leave_to_other_rules)
            })
        };
        let source_kinds = kinds(source_uses);
        let translation_kinds = kinds(translation_uses);
        if leave_to_other_rules
            && source_kinds & REPORTED_ELSEWHERE != translation_kinds & REPORTED_ELSEWHERE
        {
            continue;
        }
        if translation_kinds & ANY != 0 || source_kinds & !translation_kinds == 0 {
            continue;
        }
        let differs = |instance: &&MessageVariableInstance, other_kinds: Kinds| {
            kind(&instance.kind, leave_to_other_rules) & other_kinds == 0
        };
        let dropped = source_uses
            .iter()
            .filter(|instance| differs(instance, translation_kinds));
        let changed = translation_uses
            .iter()
            .filter(|instance| differs(instance, source_kinds));
        diagnostics.push(ComparisonDiagnostic {
            name: DiagnosticName::NoVariableTypeMismatches,
            category: DiagnosticCategory::Suspicious,
            description: format!(
                "Variable '{name}' has a mismatched type between the source and translation"
            ),
            help: Some("The variable type in the translation should match the source message. Consider a new string or update translations to match the source.".into()),
            source_span: first_span(source, dropped.chain(source_uses.iter())),
            translation_span: first_span(translation, changed.chain(translation_uses.iter())),
        });
    }
}

fn first_span<'a>(
    message: &MessageValue,
    mut uses: impl Iterator<Item = &'a MessageVariableInstance>,
) -> Option<TextRange> {
    uses.find_map(|instance| instance.span.clone())
        .filter(|range| message.raw.get(range.clone()).is_some())
        .map(|range| (range.start, range.end))
}
