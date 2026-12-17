use crate::validators::validator::Validator;
use crate::DiagnosticCategory;
use crate::{DiagnosticFix, DiagnosticName, ValueDiagnostic};
use discord_intl_database_core::{KeySymbol, MessageValue};
use discord_intl_markdown::{SyntaxKind, SyntaxNode};
use discord_intl_markdown_syntax::Syntax;

pub struct NoTrimmableWhitespace;
impl NoTrimmableWhitespace {
    pub fn new(_locale: KeySymbol) -> Self {
        Self
    }
}

impl Validator for NoTrimmableWhitespace {
    fn validate_raw(&mut self, message: &MessageValue) -> Option<Vec<ValueDiagnostic>> {
        let mut diagnostics = vec![];
        let content = &message.raw;
        let start_trimmed = content.trim_ascii_start();
        let end_trimmed = content.trim_ascii_end();

        if start_trimmed != content || end_trimmed != content {
            let mut start_fix = None;
            let mut end_fix = None;
            if start_trimmed.is_empty() {
                start_fix = Some(
                    DiagnosticFix::remove_text((0, content.len()))
                        .with_suggestion("Remove the whitespace-only content of the message"),
                );
            } else {
                let shape = Shape::new(content, message.parsed.syntax());
                let start_len = content.len() - start_trimmed.len();
                if start_trimmed != content && shape.allows_start_removal(start_len) {
                    start_fix = Some(
                        DiagnosticFix::remove_text((0, start_len))
                            .with_suggestion("Remove whitespace at the start of the message"),
                    );
                }
                if end_trimmed != content && shape.allows_end_removal() {
                    end_fix = Some(
                        DiagnosticFix::remove_text((
                            shape.end_removal_start(start_len, end_trimmed.len()),
                            content.len(),
                        ))
                        .with_suggestion("Remove whitespace at the end of the message"),
                    );
                }
            }

            let fixes = [start_fix, end_fix].into_iter().flatten().collect();

            diagnostics.push(ValueDiagnostic {
                name: DiagnosticName::NoTrimmableWhitespace,
                // Intentionally reporting no span, since this single diagnostic can apply to both
                // the start and the end of the message.
                span: None,
                category: DiagnosticCategory::Suspicious,
                description: "Avoid surrounding whitespace on messages".into(),
                help: Some("Leading and trailing whitespace are visually ambiguous when translating and leads to inconsistency".into()),
                fixes
            })
        }

        Some(diagnostics)
    }
}

/// Decides which surrounding whitespace can be removed from the parsed message without changing
/// what the rest of it parses as.
///
/// A message is parsed with blocks when it contains a blank line, and blocks can depend on the
/// surrounding whitespace: indentation starts a code block or sets the indentation of a fenced
/// code block's content, and removing the blank lines turns the message back into inline content,
/// where a code block or heading is plain text. Losing the paragraph that wraps a message made of
/// a single paragraph is the one change that is accepted.
struct Shape<'a> {
    content: &'a str,
    root: &'a SyntaxNode,
    has_blocks: bool,
}

impl<'a> Shape<'a> {
    fn new(content: &'a str, root: &'a SyntaxNode) -> Self {
        Self {
            content,
            root,
            has_blocks: root.kind() == SyntaxKind::BLOCK_DOCUMENT,
        }
    }

    fn allows_start_removal(&self, start_len: usize) -> bool {
        if !self.has_blocks {
            return true;
        }
        if !has_blank_line(&self.content[start_len..]) && !self.is_single_paragraph() {
            return false;
        }
        let first_line_indent = self.content[..start_len]
            .rsplit(['\n', '\r'])
            .next()
            .unwrap_or_default();
        first_line_indent.is_empty()
            || matches!(
                self.first_block_kind(),
                Some(
                    SyntaxKind::PARAGRAPH
                        | SyntaxKind::ATX_HEADING
                        | SyntaxKind::SETEXT_HEADING
                        | SyntaxKind::THEMATIC_BREAK
                )
            )
    }

    fn allows_end_removal(&self) -> bool {
        !self.has_blocks || self.is_single_paragraph()
    }

    /// Where the removal at the end starts for content that ends at `end`. Removing only the line
    /// break of a backslash line break would leave the backslash as visible text, so it is removed
    /// along with the whitespace.
    fn end_removal_start(&self, start_len: usize, mut end: usize) -> usize {
        while self.content[..end].ends_with('\\') && has_backslash_break_at(self.root, end - 1) {
            end = self.content[..end - 1]
                .trim_ascii_end()
                .len()
                .max(start_len);
        }
        end
    }

    /// True when the message is parsed with blocks only because of the blank lines around it, and
    /// its content is a single paragraph.
    fn is_single_paragraph(&self) -> bool {
        let mut blocks = self.blocks();
        matches!(blocks.next(), Some(SyntaxKind::PARAGRAPH))
            && blocks.next().is_none()
            && !has_blank_line(self.content.trim_ascii())
    }

    fn first_block_kind(&self) -> Option<SyntaxKind> {
        self.blocks().next()
    }

    fn blocks(&self) -> impl Iterator<Item = SyntaxKind> + '_ {
        self.root
            .children()
            .iter()
            .filter_map(|child| child.as_node())
            .map(|node| node.kind())
            .filter(|kind| *kind != SyntaxKind::BLOCK_SPACE)
    }
}

/// The same check that decides whether a message is parsed with blocks.
fn has_blank_line(text: &str) -> bool {
    text.contains("\n\n")
}

fn has_backslash_break_at(root: &SyntaxNode, offset: usize) -> bool {
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        for child in node.children() {
            if let Some(child) = child.as_node() {
                pending.push(child);
            } else if let Some(token) = child.as_token() {
                if token.kind() == SyntaxKind::BACKSLASH_BREAK
                    && token.source_position().0 == offset
                {
                    return true;
                }
            }
        }
    }
    false
}
