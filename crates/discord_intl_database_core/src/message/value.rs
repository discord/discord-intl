use serde::Serialize;

use super::source_file::FilePosition;
use super::variables::{collect_message_variables, MessageVariables};
use crate::SourceOffsetList;
use discord_intl_markdown::compiler::compile_document;
use discord_intl_markdown::{
    parse_intl_message, parse_intl_message_with_budget, AnyDocument, Budget, BudgetExceeded,
};
use discord_intl_message_utils::message_may_have_blocks;

fn serialize_message_for_serde<S>(message: &AnyDocument, s: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    compile_document(message).serialize(s)
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageValue {
    pub raw: String,
    #[serde(serialize_with = "serialize_message_for_serde")]
    pub parsed: AnyDocument,
    pub variables: MessageVariables,
    pub file_position: FilePosition,
    #[serde(skip)]
    pub source_offsets: SourceOffsetList,
}

impl MessageValue {
    /// Creates a new value including the original raw content as given and
    /// parsing the content to a compiled AST.
    pub fn from_raw(
        content: &str,
        file_position: FilePosition,
        source_offsets: SourceOffsetList,
    ) -> Self {
        let document = parse_intl_message(&content, message_may_have_blocks(content));

        Self {
            raw: content.into(),
            variables: collect_message_variables(&document.cst),
            file_position,
            parsed: document.cst,
            source_offsets,
        }
    }

    /// Creates a value the same way as [MessageValue::from_raw], spending steps from `budget`.
    /// Returns [BudgetExceeded] instead of a value when the budget runs out.
    pub fn from_raw_with_budget(
        content: &str,
        file_position: FilePosition,
        source_offsets: SourceOffsetList,
        budget: &Budget,
    ) -> Result<Self, BudgetExceeded> {
        // Checking for blocks reads the message once.
        budget.charge(content.len() as u64)?;
        let document =
            parse_intl_message_with_budget(content, message_may_have_blocks(content), budget)?;
        // Collecting the variables visits each node of the message once.
        budget.charge(content.len() as u64)?;

        Ok(Self {
            raw: content.into(),
            variables: collect_message_variables(&document.cst),
            file_position,
            parsed: document.cst,
            source_offsets,
        })
    }
}

// Messages are equal if they have the same starting raw content. Everything
// else about a message is derived from that original string.
impl PartialEq for MessageValue {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from_raw(content: &str) -> MessageValue {
        MessageValue::from_raw(content, FilePosition::fake_default(), Default::default())
    }

    fn from_raw_with_budget(
        content: &str,
        budget: &Budget,
    ) -> Result<MessageValue, BudgetExceeded> {
        MessageValue::from_raw_with_budget(
            content,
            FilePosition::fake_default(),
            Default::default(),
            budget,
        )
    }

    #[test]
    fn budgeted_values_match_unbudgeted_values() {
        for content in [
            "Hello, {name}!",
            "{count, plural, one {# [item](onClick)} other {# **items**}}",
            "# Title\n\n{kind, select, a {$[hook](hookName)} other {`code`}}",
        ] {
            let budget = Budget::unlimited();
            let value = from_raw_with_budget(content, &budget).unwrap();
            let expected = from_raw(content);
            assert_eq!(value.parsed, expected.parsed);
            assert_eq!(*value.variables, *expected.variables);

            let used = u64::MAX - budget.remaining_steps();
            assert!(from_raw_with_budget(content, &Budget::new(used, usize::MAX)).is_ok());
            assert_eq!(
                from_raw_with_budget(content, &Budget::new(used - 1, usize::MAX)).err(),
                Some(BudgetExceeded::Steps)
            );
        }
    }

    #[test]
    fn runaway_values_end_within_the_budget() {
        let content = "[a](b (".repeat(20_000);
        let budget = Budget::new(1_000_000, 64);
        assert_eq!(
            from_raw_with_budget(&content, &budget).err(),
            Some(BudgetExceeded::Steps)
        );
        let content = "{n, plural, other {".repeat(4000);
        let budget = Budget::new(u64::MAX, 64);
        assert_eq!(
            from_raw_with_budget(&content, &budget).err(),
            Some(BudgetExceeded::Depth)
        );
    }
}
