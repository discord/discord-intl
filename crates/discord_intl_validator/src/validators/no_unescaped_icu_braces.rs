use crate::diagnostic::{DiagnosticName, ValueDiagnostic};
use crate::util::braces::for_each_unparsed_brace;
use crate::validators::validator::{Validator, ValidatorContext};
use crate::DiagnosticCategory;
use discord_intl_database_core::{KeySymbol, MessageValue};
use discord_intl_markdown_syntax::Syntax;
use std::ops::ControlFlow;

/// Reports braces that are left as plain text because the ICU expression they belong to failed to
/// parse, such as `{name` or `{name, unknown}`. Literal braces must be escaped with a backslash.
pub struct NoUnescapedIcuBraces {
    context: ValidatorContext,
}

impl NoUnescapedIcuBraces {
    pub fn new(locale: KeySymbol) -> Self {
        Self {
            context: ValidatorContext::new(locale),
        }
    }
}

impl Validator for NoUnescapedIcuBraces {
    fn validate_cst(&mut self, message: &MessageValue) -> Option<Vec<ValueDiagnostic>> {
        let _ = for_each_unparsed_brace(message.parsed.syntax(), |token| {
            self.context.report(ValueDiagnostic {
                name: DiagnosticName::NoUnescapedIcuBraces,
                span: Some(token.source_position()),
                category: DiagnosticCategory::Correctness,
                description: "Unparsed ICU delimiter; escape literal braces with a backslash"
                    .into(),
                help: None,
                fixes: vec![],
            });
            ControlFlow::Continue(())
        });
        Some(std::mem::take(&mut self.context.diagnostics))
    }
}
