use crate::diagnostic::{DiagnosticName, ValueDiagnostic};
use crate::macros::cst_validation_rule;
use crate::DiagnosticCategory;
use discord_intl_markdown::{IcuSelectOrdinal, Visit, VisitWith};
use discord_intl_markdown_syntax::Syntax;

cst_validation_rule!(
    /// Reports selectordinal expressions without an `other` arm, such as
    /// `{n, selectordinal, one {#st}}`. The `other` arm is used for any number that no other arm
    /// matches. Plural expressions are covered by [crate::validators::NoMissingPluralOther].
    /// Select expressions are not checked, since their values can be a closed set.
    NoMissingSelectOrdinalOther
);

impl Visit for NoMissingSelectOrdinalOther {
    fn visit_icu_select_ordinal(&mut self, node: &IcuSelectOrdinal) {
        let has_other = node
            .arms()
            .children()
            .any(|arm| arm.selector_token().text().trim() == "other");
        if !has_other {
            self.context.report(ValueDiagnostic {
                name: DiagnosticName::NoMissingSelectOrdinalOther,
                span: Some(node.syntax().source_position()),
                category: DiagnosticCategory::Correctness,
                description: "Selectordinal expressions require an other arm".into(),
                help: None,
                fixes: vec![],
            });
        }
        node.visit_children_with(self);
    }
}
