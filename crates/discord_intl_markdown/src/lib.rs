#![feature(portable_simd)]
extern crate core;
#[cfg(feature = "allocator")]
extern crate discord_intl_allocator;

use crate::compiler::{compile_document, CompiledElement};
pub use budget::{Budget, BudgetExceeded};
pub use cst::*;
use discord_intl_markdown_syntax::Syntax;
pub use discord_intl_markdown_syntax::{
    FromSyntax, SourceText, SyntaxKind, SyntaxNode, SyntaxToken, TextPointer,
};
pub use parser::ICUMarkdownParser;

mod block_parser;
mod budget;
mod byte_lookup;
mod cjk;
pub mod compiler;
mod cst;
mod delimiter;
pub mod format;
mod lexer;
mod parser;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct MarkdownDocument {
    pub cst: AnyDocument,
}

impl MarkdownDocument {
    pub fn as_compiled(&self) -> CompiledElement {
        compile_document(&self.cst)
    }
}

/// Parse an intl message into a final AST representing the semantics of the message.
pub fn parse_intl_message(content: &str, include_blocks: bool) -> MarkdownDocument {
    let mut parser = ICUMarkdownParser::new(SourceText::from(content), include_blocks);
    parser.parse();
    let document = parser.finish().to_document();
    MarkdownDocument { cst: document }
}

/// Parse an intl message the same way as [parse_intl_message], spending steps from `budget`.
///
/// Returns [BudgetExceeded] instead of a document when the parse needs more steps than remain or
/// nests deeper than the budget's maximum depth. A document that is returned is the same as the
/// one [parse_intl_message] returns.
pub fn parse_intl_message_with_budget(
    content: &str,
    include_blocks: bool,
    budget: &Budget,
) -> Result<MarkdownDocument, BudgetExceeded> {
    budget.check()?;
    if include_blocks {
        // Finding the blocks reads each line once before parsing starts.
        budget.charge(content.len() as u64)?;
    }
    let mut parser =
        ICUMarkdownParser::with_fuel(SourceText::from(content), include_blocks, budget.fuel());
    parser.parse();
    budget.settle(parser.fuel())?;
    let document = parser.finish().to_document();
    budget.check_depth(tree_depth(document.syntax()))?;
    Ok(MarkdownDocument { cst: document })
}

/// Returns the number of node levels in the tree under `root`, counting `root` itself.
pub fn tree_depth(root: &SyntaxNode) -> usize {
    let mut max_depth = 0;
    let mut stack = vec![(root, 1)];
    while let Some((node, depth)) = stack.pop() {
        max_depth = max_depth.max(depth);
        for child in node.children() {
            if let Some(child) = child.as_node() {
                stack.push((child, depth + 1));
            }
        }
    }
    max_depth
}

/// Return a new MarkdownDocument with the given content as the only value, treated as a raw string
/// with no parsing or semantics applied.
pub fn raw_string_to_document(content: &str) -> MarkdownDocument {
    let cst = AnyDocument::from_syntax(SyntaxNode::new(
        SyntaxKind::INLINE_CONTENT,
        0,
        [SyntaxToken::from_str(SyntaxKind::TEXT, 0, content).into()].into_iter(),
    ));
    MarkdownDocument { cst }
}
