use discord_intl_markdown_syntax::{
    SyntaxKind as K, SyntaxNode, SyntaxToken, TextPointer, TreeBuilder,
};

#[test]
fn prepended_trivia_preserves_the_main_text_position() {
    for indent in ["    ", "\t", " \t"] {
        let text: std::sync::Arc<str> = format!("{indent}!!{{name}}!!").into();
        let mut builder = TreeBuilder::new(text.clone());
        builder.start_node(K::INLINE_CONTENT);
        builder.prepend_leading_trivia(indent);
        builder.push_token(SyntaxToken::new(
            K::VERBATIM_LINE,
            indent.len() as u32,
            TextPointer::new(
                text.clone(),
                indent.len() as u32,
                (text.len() - indent.len()) as u32,
            ),
        ));
        builder.finish_node();
        let node = builder.finish().into_node();
        let token = node.iter_tokens().next().unwrap();
        assert_eq!(token.text_offset(), 0);
        assert_eq!(token.source_position(), (indent.len(), text.len()));
        assert_eq!(token.text(), "!!{name}!!");
        assert_eq!(token.full_text(), &*text);
    }
}

#[test]
fn grouped_text_uses_the_first_token_origin_before_nodes_and_at_the_end() {
    let node = SyntaxNode::new(
        K::INLINE_CONTENT,
        3,
        [
            SyntaxToken::from_str(K::TEXT, 3, "é ").into(),
            SyntaxNode::new(
                K::TEXT_SPAN,
                6,
                [SyntaxToken::from_str(K::TEXT, 6, "x").into()],
            )
            .into(),
            SyntaxToken::from_str(K::TEXT, 7, "😀").into(),
        ],
    );
    let ranges: Vec<_> = node
        .children()
        .iter()
        .map(|child| child.node().source_position())
        .collect();
    assert_eq!(ranges, [(3, 6), (6, 7), (7, 11)]);
}

#[test]
fn parent_origins_skip_missing_children() {
    let mut builder = TreeBuilder::new("\n\n😀".into());
    builder.start_node(K::BLOCK_DOCUMENT);
    builder.push_token(SyntaxToken::from_str(K::LINE_ENDING, 0, "\n\n"));
    builder.start_node(K::PARAGRAPH);
    builder.push_missing();
    builder.push_token(SyntaxToken::from_str(K::TEXT, 2, "😀"));
    builder.finish_node();
    builder.finish_node();
    let root = builder.finish().into_node();
    assert_eq!(root.get(1).unwrap().node().source_position(), (2, 6));
}
