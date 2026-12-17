use discord_intl_markdown::{SyntaxKind, SyntaxNode, SyntaxToken};
use std::ops::ControlFlow;

/// Returns true when any brace in the tree under `root` failed to parse as part of an ICU
/// expression.
pub(crate) fn has_unparsed_braces(root: &SyntaxNode) -> bool {
    for_each_unparsed_brace(root, |_| ControlFlow::Break(())).is_break()
}

/// Calls `f` with each brace in the tree under `root` that failed to parse as part of an ICU
/// expression, in source order, until `f` breaks.
pub(crate) fn for_each_unparsed_brace(
    root: &SyntaxNode,
    mut f: impl FnMut(&SyntaxToken) -> ControlFlow<()>,
) -> ControlFlow<()> {
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        for child in node.children() {
            if let Some(token) = child.as_token() {
                if is_unparsed_brace(node, token.kind()) {
                    f(token)?;
                }
            }
        }
        pending.extend(
            node.children()
                .iter()
                .rev()
                .filter_map(|child| child.as_node()),
        );
    }
    ControlFlow::Continue(())
}

/// An ICU expression that fails to parse is rewound into plain text, leaving its braces as bare
/// tokens in a text span. Escaped braces and braces in code spans have their own token kinds.
pub(crate) fn is_unparsed_brace(parent: &SyntaxNode, token: SyntaxKind) -> bool {
    parent.kind() == SyntaxKind::TEXT_SPAN
        && matches!(
            token,
            SyntaxKind::LCURLY
                | SyntaxKind::RCURLY
                | SyntaxKind::UNSAFE_LCURLY
                | SyntaxKind::UNSAFE_RCURLY
        )
}
