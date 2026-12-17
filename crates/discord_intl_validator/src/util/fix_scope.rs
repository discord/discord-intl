use crate::util::braces::has_unparsed_braces;
use discord_intl_database_core::MessageValue;
use discord_intl_markdown::{SyntaxKind, SyntaxNode};
use discord_intl_markdown_syntax::Syntax;
use std::cell::OnceCell;

/// What a rule needs to know about a message to offer fixes that edit its ICU syntax without
/// creating new parse errors.
///
/// A brace that failed to parse is retried as the start of an ICU expression with whatever text
/// follows it, so an edit anywhere after it can change what it pairs with. Fixes are only offered
/// for messages where every brace parsed.
pub(crate) struct FixScope {
    text: String,
    root: SyntaxNode,
    all_braces_parsed: OnceCell<bool>,
}

impl FixScope {
    pub(crate) fn new(message: &MessageValue) -> Self {
        Self {
            text: message.raw.clone(),
            root: message.parsed.syntax().clone(),
            all_braces_parsed: OnceCell::new(),
        }
    }

    /// True when every brace in the message is part of a parsed ICU expression, which fixes to ICU
    /// syntax require.
    pub(crate) fn allows_fixes(&self) -> bool {
        *self.all_braces_parsed.get_or_init(|| {
            crate::budget::charge(self.text.len());
            !has_unparsed_braces(&self.root)
        })
    }

    /// True when the message was parsed with block syntax, where the start of each line can begin
    /// a heading, list, or code block.
    pub(crate) fn has_blocks(&self) -> bool {
        self.root.kind() == SyntaxKind::BLOCK_DOCUMENT
    }

    /// True when nothing but spaces and tabs come before `offset` on its line.
    pub(crate) fn starts_line(&self, offset: usize) -> bool {
        self.text.as_bytes()[..offset]
            .iter()
            .rev()
            .take_while(|byte| !matches!(byte, b'\n' | b'\r'))
            .all(|byte| matches!(byte, b' ' | b'\t'))
    }

    /// True when removing `range` would join lines in a message with block syntax, which can change
    /// the kind of block that the rest of the line belongs to.
    pub(crate) fn removal_joins_lines(&self, range: (usize, usize)) -> bool {
        self.has_blocks() && self.text(range).contains(['\n', '\r'])
    }

    pub(crate) fn text_len(&self) -> usize {
        self.text.len()
    }

    pub(crate) fn text(&self, range: (usize, usize)) -> &str {
        &self.text[range.0..range.1]
    }
}
