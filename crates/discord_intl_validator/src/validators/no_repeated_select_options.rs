use crate::diagnostic::{DiagnosticName, ValueDiagnostic};
use crate::macros::cst_validation_rule;
use crate::DiagnosticCategory;
use discord_intl_markdown::{IcuPluralArms, IcuSelect, IcuSelectOrdinal, Visit, VisitWith};
use discord_intl_markdown_syntax::Syntax;
use std::collections::HashSet;

cst_validation_rule!(
    /// Reports a select or selectordinal arm whose selector is repeated by a later arm, such as the
    /// first `a` in `{kind, select, a {A} a {B} other {C}}`. Only the last of the repeated arms can be
    /// matched. Plural expressions are covered by [crate::validators::NoRepeatedPluralOptions].
    NoRepeatedSelectOptions
);

impl NoRepeatedSelectOptions {
    fn check(&mut self, arms: IcuPluralArms) {
        let arms: Vec<_> = arms.children().collect();
        let mut later = HashSet::new();
        let mut repeated = vec![];
        for arm in arms.iter().rev() {
            let selector = arm.selector_token();
            let selector = selector.text().trim();
            if !later.insert(selector.to_string()) {
                repeated.push((arm.syntax().source_position(), selector.to_string()));
            }
        }
        for (span, selector) in repeated.into_iter().rev() {
            self.context.report(ValueDiagnostic {
                name: DiagnosticName::NoRepeatedSelectOptions,
                span: Some(span),
                category: DiagnosticCategory::Correctness,
                description: format!("Duplicate selector {selector}"),
                help: None,
                fixes: vec![],
            });
        }
    }
}

impl Visit for NoRepeatedSelectOptions {
    fn visit_icu_select(&mut self, node: &IcuSelect) {
        self.check(node.arms());
        node.visit_children_with(self);
    }

    fn visit_icu_select_ordinal(&mut self, node: &IcuSelectOrdinal) {
        self.check(node.arms());
        node.visit_children_with(self);
    }
}
