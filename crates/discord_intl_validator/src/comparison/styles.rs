use super::{diagnostic, ComparisonDiagnostic};
use crate::diagnostic::{DiagnosticName, TextRange};
use discord_intl_database_core::MessageValue;
use discord_intl_markdown::{IcuDate, IcuNumber, IcuTime, Visit, VisitWith};
use discord_intl_markdown_syntax::{Syntax, SyntaxNode};
use std::collections::{BTreeMap, BTreeSet};

/// `NoChangedDateTimeStyles`: reports a translation whose date and time variables do not use the
/// same styles as the source, including explicit patterns such as `yyyy-MM-dd`.
pub(super) fn no_changed_date_time_styles(
    source: &MessageValue,
    translation: &MessageValue,
    diagnostics: &mut Vec<ComparisonDiagnostic>,
) {
    if DateTimeStyles::collect(source) != DateTimeStyles::collect(translation) {
        diagnostics.push(diagnostic(
            DiagnosticName::NoChangedDateTimeStyles,
            "Translation must preserve date/time styles".into(),
            None,
            None,
        ));
    }
}

/// `NoChangedNumberStyles`: reports each number variable whose styles differ between the source
/// and the translation, when either message gives it a style such as `percent`.
pub(super) fn no_changed_number_styles(
    source: &MessageValue,
    translation: &MessageValue,
    diagnostics: &mut Vec<ComparisonDiagnostic>,
) {
    let source_styles = NumberStyles::collect(source);
    let translation_styles = NumberStyles::collect(translation);
    let names = source_styles
        .keys()
        .chain(translation_styles.keys())
        .collect::<BTreeSet<_>>();
    for name in names {
        let expected = source_styles.get(name);
        let actual = translation_styles.get(name);
        let explicit = expected
            .into_iter()
            .chain(actual)
            .any(|(styles, _)| styles.iter().any(|style| !style.is_empty()));
        if !explicit || expected.map(|(styles, _)| styles) == actual.map(|(styles, _)| styles) {
            continue;
        }
        diagnostics.push(diagnostic(
            DiagnosticName::NoChangedNumberStyles,
            format!("Translation must preserve the number styles of {name}"),
            expected.map(|(_, span)| *span),
            actual.map(|(_, span)| *span),
        ));
    }
}

/// The styles used by each date and time variable, keyed by name and expression kind.
struct DateTimeStyles<'a> {
    text: &'a str,
    styles: BTreeMap<(String, String), BTreeSet<String>>,
}

impl<'a> DateTimeStyles<'a> {
    fn collect(message: &'a MessageValue) -> BTreeMap<(String, String), BTreeSet<String>> {
        let mut collector = Self {
            text: &message.raw,
            styles: BTreeMap::new(),
        };
        message.parsed.visit_with(&mut collector);
        collector.styles
    }

    fn add(&mut self, node: &SyntaxNode, name: &str, style: Option<&SyntaxNode>) {
        self.styles
            .entry((name.to_owned(), format!("{:?}", node.kind())))
            .or_default()
            .insert(style_text(style, self.text));
    }
}

impl Visit for DateTimeStyles<'_> {
    fn visit_icu_date(&mut self, node: &IcuDate) {
        let style = node.style();
        self.add(
            node.syntax(),
            node.ident_token().text(),
            style.as_ref().map(Syntax::syntax),
        );
        node.visit_children_with(self);
    }

    fn visit_icu_time(&mut self, node: &IcuTime) {
        let style = node.style();
        self.add(
            node.syntax(),
            node.ident_token().text(),
            style.as_ref().map(Syntax::syntax),
        );
        node.visit_children_with(self);
    }
}

/// The styles used by each number variable, an empty string for no style, with the span of the
/// first number expression.
struct NumberStyles<'a> {
    text: &'a str,
    styles: BTreeMap<String, (BTreeSet<String>, TextRange)>,
}

impl<'a> NumberStyles<'a> {
    fn collect(message: &'a MessageValue) -> BTreeMap<String, (BTreeSet<String>, TextRange)> {
        let mut collector = Self {
            text: &message.raw,
            styles: BTreeMap::new(),
        };
        message.parsed.visit_with(&mut collector);
        collector.styles
    }
}

impl Visit for NumberStyles<'_> {
    fn visit_icu_number(&mut self, node: &IcuNumber) {
        let style = node.style();
        let style = style_text(style.as_ref().map(Syntax::syntax), self.text);
        self.styles
            .entry(node.ident_token().text().to_owned())
            .or_insert_with(|| (BTreeSet::new(), node.syntax().source_position()))
            .0
            .insert(style);
        node.visit_children_with(self);
    }
}

/// The style of a date, time or number expression as written, such as `short`, `yyyy-MM-dd` or
/// `percent`, or an empty string when it has none.
fn style_text(style: Option<&SyntaxNode>, text: &str) -> String {
    style
        .map(|style| {
            let (start, end) = style.source_position();
            text.get(start..end)
                .unwrap_or_default()
                .trim()
                .trim_start_matches(',')
                .trim()
                .to_owned()
        })
        .unwrap_or_default()
}
