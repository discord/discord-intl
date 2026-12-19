use discord_intl_database_core::{KeySymbol, MessageValue};

use crate::diagnostic::ValueDiagnostic;
use crate::util::fix_scope::FixScope;

pub trait Validator {
    fn validate_raw(&mut self, _message: &MessageValue) -> Option<Vec<ValueDiagnostic>> {
        None
    }

    fn validate_cst(&mut self, _message: &MessageValue) -> Option<Vec<ValueDiagnostic>> {
        None
    }
}

pub struct ValidatorContext {
    pub locale: KeySymbol,
    pub diagnostics: Vec<ValueDiagnostic>,
    pub(crate) fix_scope: Option<FixScope>,
}

impl ValidatorContext {
    /// A context for validating a message written in `locale`, a BCP-47 tag whose plural rules
    /// are found as described in [crate::plural_rules_locales].
    pub fn new(locale: KeySymbol) -> Self {
        Self {
            locale,
            diagnostics: vec![],
            fix_scope: None,
        }
    }

    /// Returns the scope for fixes to the message being validated, when it allows fixes to its ICU
    /// syntax.
    pub(crate) fn fixes(&self) -> Option<&FixScope> {
        self.fix_scope.as_ref().filter(|scope| scope.allows_fixes())
    }

    pub fn report(&mut self, diagnostic: ValueDiagnostic) {
        self.diagnostics.push(diagnostic);
    }
}
