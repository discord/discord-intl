use crate::diagnostic::{DiagnosticName, ValueDiagnostic};
use crate::util::braces::has_unparsed_braces;
use crate::validators::validator::{Validator, ValidatorContext};
use crate::{DiagnosticCategory, DiagnosticFix};
use discord_intl_database_core::{KeySymbol, MessageValue};
use discord_intl_markdown::{Icu, Visit, VisitWith};
use discord_intl_markdown_syntax::Syntax;

pub struct NoUnsafeVariableSyntax {
    context: ValidatorContext,
    /// Where the closing `}!!` of each unsafe variable ends.
    closer_ends: Vec<usize>,
}

impl NoUnsafeVariableSyntax {
    pub fn new(locale: KeySymbol) -> Self {
        Self {
            context: ValidatorContext::new(locale),
            closer_ends: vec![],
        }
    }
}

impl Validator for NoUnsafeVariableSyntax {
    fn validate_cst(&mut self, message: &MessageValue) -> Option<Vec<ValueDiagnostic>> {
        self.closer_ends.clear();
        message.parsed.visit_with(self);
        let mut diagnostics = self.context.diagnostics.clone();
        if diagnostics.is_empty() {
            return Some(diagnostics);
        }
        // Checking the braces reads the message again, beyond the walk each rule is charged for.
        if !crate::budget::charge(message.raw.len()) {
            return Some(diagnostics);
        }
        // A brace that failed to parse is retried with whatever text follows it, so removing
        // markers anywhere after it can complete an expression that did not parse before.
        let all_braces_parsed = !has_unparsed_braces(message.parsed.syntax());
        self.closer_ends.sort_unstable();
        for diagnostic in &mut diagnostics {
            let opener = diagnostic.fixes.first().map(|fix| fix.source_span.0);
            if !all_braces_parsed
                || opener.is_some_and(|start| self.forms_opener(&message.raw, start))
            {
                diagnostic.fixes.clear();
            }
        }
        Some(diagnostics)
    }
}

impl NoUnsafeVariableSyntax {
    /// True when replacing the `!!{` at `start` with `{` would join it with the `!` before it into
    /// a new unsafe opener, such as `!!!!{a}!!` becoming `!!{a}`. The `!!` that end another unsafe
    /// variable's `}!!` stay part of it, so `!!{a}!!!!{b}!!` can become `!!{a}!!{b}`.
    fn forms_opener(&self, text: &str, start: usize) -> bool {
        let run = text.as_bytes()[..start]
            .iter()
            .rev()
            .take_while(|byte| **byte == b'!')
            .count();
        let free = if run >= 2 && self.closer_ends.binary_search(&(start - run + 2)).is_ok() {
            run - 2
        } else {
            run
        };
        free >= 2
    }
}

impl Visit for NoUnsafeVariableSyntax {
    fn visit_icu(&mut self, node: &Icu) {
        if node.is_unsafe() {
            self.closer_ends
                .push(node.r_curly_token().source_position().1);
            self.context.report(ValueDiagnostic {
                name: DiagnosticName::NoUnsafeVariableSyntax,
                span: Some(node.syntax().source_position()),
                category: DiagnosticCategory::Style,
                description: String::from(
                    "Unsafe syntax `!!{}!!` has no effect in discord-intl and should be removed.",
                ),
                help: None,
                fixes: vec![
                    DiagnosticFix::replace_token(&node.l_curly_token(), "{"),
                    DiagnosticFix::replace_token(&node.r_curly_token(), "}"),
                ],
            });
        }
        node.visit_children_with(self);
    }
}
