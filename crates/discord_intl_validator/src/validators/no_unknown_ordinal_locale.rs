use crate::diagnostic::{DiagnosticName, ValueDiagnostic};
use crate::macros::cst_validation_rule;
use crate::util::plural_rules::get_valid_ordinal_selectors;
use crate::util::selectors::is_canonical_exact_selector;
use crate::DiagnosticCategory;
use discord_intl_markdown::{IcuSelectOrdinal, Visit, VisitWith};
use discord_intl_markdown_syntax::Syntax;

cst_validation_rule!(
    /// Reports selectordinal arms in a locale without known ordinal rules, since their selectors
    /// cannot be checked. Exact selectors such as `=1` are always allowed.
    NoUnknownOrdinalLocale
);

impl Visit for NoUnknownOrdinalLocale {
    fn visit_icu_select_ordinal(&mut self, node: &IcuSelectOrdinal) {
        if get_valid_ordinal_selectors(&self.context.locale).is_none() {
            for arm in node.arms().children() {
                if !is_canonical_exact_selector(arm.selector_token().text().trim()) {
                    self.context.report(ValueDiagnostic {
                        name: DiagnosticName::NoUnknownOrdinalLocale,
                        span: Some(arm.syntax().source_position()),
                        category: DiagnosticCategory::Correctness,
                        description: "Ordinal rules are unavailable for the locale".into(),
                        help: None,
                        fixes: vec![],
                    });
                }
            }
        }
        node.visit_children_with(self);
    }
}
