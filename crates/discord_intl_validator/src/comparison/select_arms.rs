use super::{diagnostic, ComparisonDiagnostic};
use crate::diagnostic::{DiagnosticName, TextRange};
use discord_intl_database_core::MessageValue;
use discord_intl_markdown::{
    IcuPlural, IcuPluralArms, IcuSelect, IcuSelectOrdinal, Visit, VisitWith,
};
use discord_intl_markdown_syntax::Syntax;
use std::collections::{BTreeMap, BTreeSet};

/// `NoChangedSelectArms`: reports each variable whose expression kind, select values or exact
/// selectors differ between the source and the translation.
pub(super) fn no_changed_select_arms(
    source: &MessageValue,
    translation: &MessageValue,
    diagnostics: &mut Vec<ComparisonDiagnostic>,
) {
    let source_arms = SelectArms::collect(source);
    let translation_arms = SelectArms::collect(translation);
    let keys = source_arms
        .keys()
        .chain(translation_arms.keys())
        .collect::<BTreeSet<_>>();
    for key in keys {
        let expected = source_arms.get(key);
        let actual = translation_arms.get(key);
        if expected.map(|(selectors, _)| selectors) == actual.map(|(selectors, _)| selectors) {
            continue;
        }
        let (source_span, translation_span) = match (expected, actual) {
            (Some((_, span)), _) => (Some(*span), None),
            (None, Some((_, span))) => (None, Some(*span)),
            (None, None) => continue,
        };
        diagnostics.push(diagnostic(
            DiagnosticName::NoChangedSelectArms,
            format!(
                "Translation must preserve expression type and select/exact alternatives for {}",
                key.0
            ),
            source_span,
            translation_span,
        ));
    }
}

/// The selectors of each select variable, and the exact selectors of each plural and
/// selectordinal variable that has any, keyed by name and expression kind, with the span of the
/// first expression.
#[derive(Default)]
struct SelectArms {
    arms: BTreeMap<(String, String), (BTreeSet<String>, TextRange)>,
}

impl SelectArms {
    fn collect(
        message: &MessageValue,
    ) -> BTreeMap<(String, String), (BTreeSet<String>, TextRange)> {
        let mut collector = Self::default();
        message.parsed.visit_with(&mut collector);
        collector.arms
    }

    fn add(&mut self, node: &impl Syntax, name: &str, arms: IcuPluralArms, exact_only: bool) {
        let node = node.syntax();
        let selectors = arms
            .children()
            .map(|arm| arm.selector_token().text().trim().to_owned())
            .filter(|selector| !exact_only || selector.starts_with('='))
            .collect::<BTreeSet<_>>();
        if !exact_only || !selectors.is_empty() {
            self.arms
                .entry((name.to_owned(), format!("{:?}", node.kind())))
                .or_insert_with(|| (BTreeSet::new(), node.source_position()))
                .0
                .extend(selectors);
        }
    }
}

impl Visit for SelectArms {
    fn visit_icu_plural(&mut self, node: &IcuPlural) {
        self.add(node, node.ident_token().text(), node.arms(), true);
        node.visit_children_with(self);
    }

    fn visit_icu_select(&mut self, node: &IcuSelect) {
        self.add(node, node.ident_token().text(), node.arms(), false);
        node.visit_children_with(self);
    }

    fn visit_icu_select_ordinal(&mut self, node: &IcuSelectOrdinal) {
        self.add(node, node.ident_token().text(), node.arms(), true);
        node.visit_children_with(self);
    }
}
