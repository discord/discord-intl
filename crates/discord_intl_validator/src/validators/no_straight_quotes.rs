use crate::validators::validator::Validator;
use crate::{DiagnosticCategory, DiagnosticName, ValueDiagnostic};
use discord_intl_database_core::{KeySymbol, MessageValue};
use discord_intl_markdown::{AnyCodeBlock, Autolink, CodeSpan, TextSpan, Visit, VisitWith};
use discord_intl_markdown_syntax::Syntax;

/// Reports paired straight quotation marks in prose, not apostrophes or code.
pub struct NoStraightQuotes;

impl NoStraightQuotes {
    pub fn new(_locale: KeySymbol) -> Self {
        Self
    }
}

impl Validator for NoStraightQuotes {
    fn validate_cst(&mut self, message: &MessageValue) -> Option<Vec<ValueDiagnostic>> {
        let mut visitor = QuoteVisitor {
            source: &message.raw,
            diagnostics: vec![],
        };
        message.parsed.visit_with(&mut visitor);
        Some(visitor.diagnostics)
    }
}

struct QuoteVisitor<'a> {
    source: &'a str,
    diagnostics: Vec<ValueDiagnostic>,
}

impl Visit for QuoteVisitor<'_> {
    fn visit_text_span(&mut self, node: &TextSpan) {
        let (start, end) = node.syntax().source_position();
        let Some(text) = self.source.get(start..end) else {
            return;
        };
        let mut chars = text.char_indices().peekable();
        let mut previous = None;
        let mut open: Option<(usize, char)> = None;
        while let Some((offset, ch)) = chars.next() {
            let next = chars.peek().map(|(_, c)| *c);
            if matches!(ch, '\n' | '\r') {
                open = None;
            } else if matches!(ch, '\'' | '"') && previous != Some('\\') {
                if let Some((begin, quote)) = open {
                    if ch == quote
                        && previous.is_some_and(|c: char| !c.is_whitespace())
                        && !next.is_some_and(|c| c.is_alphanumeric())
                    {
                        self.diagnostics.push(ValueDiagnostic {
                            name: DiagnosticName::NoStraightQuotes,
                            span: Some((start + begin, start + offset + ch.len_utf8())),
                            category: DiagnosticCategory::Style,
                            description: "Prefer typographic quotation marks in messages".into(),
                            help: Some("Use curly quotation marks for prose; keep apostrophes in contractions.".into()),
                            fixes: vec![],
                        });
                        open = None;
                    }
                } else if !previous.is_some_and(|c: char| c.is_alphanumeric())
                    && next.is_some_and(|c| !c.is_whitespace())
                {
                    open = Some((offset, ch));
                }
            }
            previous = Some(ch);
        }
    }

    // Code and URLs are literals, not prose.
    fn visit_code_span(&mut self, _node: &CodeSpan) {}
    fn visit_any_code_block(&mut self, _node: &AnyCodeBlock) {}
    fn visit_autolink(&mut self, _node: &Autolink) {}
}
