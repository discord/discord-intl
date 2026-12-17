use crate::diagnostic::{DiagnosticName, ValueDiagnostic};
use crate::macros::cst_validation_rule;
use crate::util::plural_rules::get_valid_ordinal_selectors;
use crate::util::selectors::is_canonical_exact_selector;
use crate::DiagnosticCategory;
use discord_intl_markdown::{IcuSelectOrdinal, Visit, VisitWith};
use discord_intl_markdown_syntax::Syntax;

cst_validation_rule!(
    /// Reports selectordinal arms whose selector is not an ordinal category of the locale, such as
    /// `many` in English. Exact selectors such as `=1` are always allowed. Locales without known
    /// ordinal rules are covered by [crate::validators::NoUnknownOrdinalLocale].
    NoInvalidOrdinalSelector
);

impl Visit for NoInvalidOrdinalSelector {
    fn visit_icu_select_ordinal(&mut self, node: &IcuSelectOrdinal) {
        if let Some(valid) = get_valid_ordinal_selectors(&self.context.locale) {
            for arm in node.arms().children() {
                let selector = arm.selector_token();
                let selector = selector.text().trim();
                if !is_canonical_exact_selector(selector) && !valid.contains(selector) {
                    self.context.report(ValueDiagnostic {
                        name: DiagnosticName::NoInvalidOrdinalSelector,
                        span: Some(arm.syntax().source_position()),
                        category: DiagnosticCategory::Correctness,
                        description: "Invalid ordinal selector for the locale".into(),
                        help: None,
                        fixes: vec![],
                    });
                }
            }
        }
        node.visit_children_with(self);
    }
}
