use crate::diagnostic::{DiagnosticName, ValueDiagnostic};
use crate::macros::cst_validation_rule;
use crate::util::selectors::canonical_integer;
use crate::DiagnosticCategory;
use discord_intl_markdown::{IcuPlural, IcuPluralArms, IcuSelectOrdinal, Visit, VisitWith};
use discord_intl_markdown_syntax::Syntax;

cst_validation_rule!(
    /// Reports exact plural and selectordinal selectors that are not written as canonical signed
    /// decimal integers, such as `=01` or `=-0`. Two spellings of the same number would select the
    /// same value.
    NoNonCanonicalExactSelectors
);

impl NoNonCanonicalExactSelectors {
    fn check(&mut self, arms: IcuPluralArms) {
        for arm in arms.children() {
            let selector = arm.selector_token();
            let exact = selector.text().trim().strip_prefix('=');
            if exact.is_some_and(|value| !canonical_integer(value)) {
                self.context.report(ValueDiagnostic {
                    name: DiagnosticName::NoNonCanonicalExactSelectors,
                    span: Some(arm.syntax().source_position()),
                    category: DiagnosticCategory::Correctness,
                    description: "Exact selectors require canonical signed decimal integers".into(),
                    help: None,
                    fixes: vec![],
                });
            }
        }
    }
}

impl Visit for NoNonCanonicalExactSelectors {
    fn visit_icu_plural(&mut self, node: &IcuPlural) {
        self.check(node.arms());
        node.visit_children_with(self);
    }

    fn visit_icu_select_ordinal(&mut self, node: &IcuSelectOrdinal) {
        self.check(node.arms());
        node.visit_children_with(self);
    }
}
