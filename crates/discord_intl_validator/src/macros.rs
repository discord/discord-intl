/// Create the boilerplate for a standard validation rule using `validate_cst`
/// as the entrypoint for validating a message.
macro_rules! cst_validation_rule {
    ($(#[$attr:meta])* $name:ident) => {
        $(#[$attr])*
        pub struct $name {
            context: crate::validators::validator::ValidatorContext,
        }

        impl $name {
            /// The rule for messages written in `locale`, a BCP-47 tag whose plural rules are
            /// found as described in [crate::plural_rules_locales].
            pub fn new(locale: discord_intl_database_core::KeySymbol) -> Self {
                Self {
                    context: crate::validators::validator::ValidatorContext::new(locale),
                }
            }
        }

        impl crate::validators::validator::Validator for $name {
            fn validate_cst(
                &mut self,
                message: &discord_intl_database_core::MessageValue,
            ) -> Option<Vec<crate::diagnostic::ValueDiagnostic>> {
                self.context.fix_scope = Some(crate::util::fix_scope::FixScope::new(message));
                message.parsed.visit_with(self);
                Some(self.context.diagnostics.clone())
            }
        }
    };
}

pub(crate) use cst_validation_rule;
