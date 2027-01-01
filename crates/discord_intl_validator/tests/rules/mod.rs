mod no_avoidable_exact_plurals;
mod no_invalid_ordinal_selector;
mod no_invalid_plural_selector;
mod no_missing_plural_other;
mod no_missing_select_ordinal_other;
mod no_non_canonical_exact_selectors;
mod no_non_exhaustive_plurals;
mod no_repeated_plural_names;
mod no_repeated_select_options;
mod no_straight_quotes;
mod no_trimmable_whitespace;
mod no_unescaped_icu_braces;
mod no_unknown_ordinal_locale;
mod no_unnecessary_plural;
mod no_unsafe_variable_syntax;
mod no_variable_type_mismatches;

use discord_intl_database_core::{FilePosition, MessageValue, SourceOffsetList};
use discord_intl_markdown::{SyntaxKind, SyntaxNode};
use discord_intl_markdown_syntax::Syntax;

/// Counts the braces in `content` that failed to parse as part of an ICU expression.
pub fn unparsed_braces(content: &str) -> usize {
    fn count(node: &SyntaxNode) -> usize {
        node.children()
            .iter()
            .map(|child| match (child.as_node(), child.as_token()) {
                (Some(child), _) => count(child),
                (_, Some(token)) => usize::from(
                    node.kind() == SyntaxKind::TEXT_SPAN
                        && matches!(
                            token.kind(),
                            SyntaxKind::LCURLY
                                | SyntaxKind::RCURLY
                                | SyntaxKind::UNSAFE_LCURLY
                                | SyntaxKind::UNSAFE_RCURLY
                        ),
                ),
                _ => 0,
            })
            .sum()
    }
    let message = MessageValue::from_raw(
        content,
        FilePosition::fake_default(),
        SourceOffsetList::default(),
    );
    count(message.parsed.syntax())
}

/// A small deterministic generator for property tests over message content.
pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    pub fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}
