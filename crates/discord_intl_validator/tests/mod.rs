#[cfg(test)]
mod harness {
    use discord_intl_database_core::{
        key_symbol, FilePosition, KeySymbolMap, MessageDefinitionSource, MessageTranslationSource,
        MessageValue, SourceOffsetList,
    };
    use discord_intl_database_js_source::JsMessageSource;
    use discord_intl_database_json_source::JsonMessageSource;
    use discord_intl_validator::validators::validator::Validator;
    use discord_intl_validator::{DiagnosticName, TextRange, ValueDiagnostic};

    pub fn json_source_file(file_name: &str, content: &str) -> KeySymbolMap<MessageValue> {
        let Ok(raw_messages) =
            JsonMessageSource.extract_translations(key_symbol(file_name), content)
        else {
            panic!("Unparseable JSON messages content");
        };

        let mut messages = KeySymbolMap::default();
        for message in raw_messages {
            messages.insert(message.name, message.value);
        }
        messages
    }

    #[allow(unused)]
    pub fn js_source_file(file_name: &str, content: &str) -> KeySymbolMap<MessageValue> {
        let Ok((_, raw_messages)) =
            JsMessageSource.extract_definitions(key_symbol(file_name), content)
        else {
            panic!("Unparseable JSON messages content");
        };

        let mut messages = KeySymbolMap::default();
        for message in raw_messages {
            messages.insert(message.name, message.value);
        }
        messages
    }

    pub fn define_single_message(key: &str, content: &str) -> MessageValue {
        let mut messages = json_source_file(
            "single_message.json",
            &format!(
                r#"{{
                    "{key}": "{content}"
                }}"#
            ),
        );
        let key = key_symbol(key);
        messages.remove(&key).unwrap()
    }

    /// A message with `content` as its raw text, parsed the same way as any other message.
    #[allow(unused)]
    pub fn raw_message(content: &str) -> MessageValue {
        MessageValue::from_raw(
            content,
            FilePosition::fake_default(),
            SourceOffsetList::default(),
        )
    }

    /// The name, span and description of each diagnostic, for comparing with expected results.
    #[allow(unused)]
    pub fn summarize(diagnostics: &[ValueDiagnostic]) -> Vec<(DiagnosticName, TextRange, String)> {
        diagnostics
            .iter()
            .map(|diagnostic| {
                (
                    diagnostic.name,
                    diagnostic.span.expect("diagnostic span"),
                    diagnostic.description.clone(),
                )
            })
            .collect()
    }

    pub fn has_matching_diagnostic(
        diagnostics: &Vec<ValueDiagnostic>,
        name: DiagnosticName,
        span: TextRange,
    ) -> bool {
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.name == name && diagnostic.span.is_some_and(|s| s == span))
    }

    pub fn validate_with(
        message: &MessageValue,
        mut validator: impl Validator,
    ) -> Option<Vec<ValueDiagnostic>> {
        validator.validate_cst(&message)
    }
}

mod budget;
mod comparison;
mod locales;
mod plural_fixes;
mod rules;
mod translation;
mod variables;
