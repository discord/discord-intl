use discord_intl_markdown::{parse_intl_message, SyntaxKind as K};
use discord_intl_markdown_syntax::Syntax;

#[test]
fn indented_code_block_tokens_keep_source_byte_positions() {
    for indent in ["    ", "     ", "\t", " \t", "\t "] {
        for body in ["plain", "!!{name}!!", "plain {name}", "é😀 !!{name}!!"] {
            for ending in ["\n\n", "\r\n\r\n", "\n    next\n\n", "\r\n    next\n\n"] {
                let text = format!("{indent}{body}{ending}");
                let parsed = parse_intl_message(&text, true);
                for token in parsed.cst.syntax().iter_tokens() {
                    let (start, end) = token.source_position();
                    assert_eq!(
                        text.get(start..end),
                        Some(token.text()),
                        "{text:?}: {token:?}"
                    );
                }
                let (start, end) = parsed.cst.syntax().source_position();
                assert_eq!((start, end), (0, text.len()), "{text:?}");
            }
        }
    }
}

#[test]
fn indented_markers_use_the_original_token_range() {
    let text = "    !!{name}!!\n\n";
    let parsed = parse_intl_message(text, true);
    let token = parsed
        .cst
        .syntax()
        .iter_tokens()
        .find(|token| token.kind() == K::VERBATIM_LINE)
        .unwrap();
    assert_eq!(token.source_position(), (4, 14));
    assert_eq!(token.text(), "!!{name}!!");
}

#[test]
fn paragraphs_after_blank_lines_keep_source_byte_positions() {
    for (text, expected) in [
        ("\n\n😀", vec![(2, 6)]),
        ("\n\né", vec![(2, 4)]),
        ("\n\nplain", vec![(2, 7)]),
        ("\r\n\r\n😀", vec![(4, 8)]),
        ("before\n\n😀", vec![(0, 6), (8, 12)]),
    ] {
        let parsed = parse_intl_message(text, true);
        let ranges: Vec<_> = parsed
            .cst
            .syntax()
            .children()
            .iter()
            .filter_map(|element| element.as_node())
            .filter(|node| node.kind() == K::PARAGRAPH)
            .map(|node| node.source_position())
            .collect();
        assert_eq!(ranges, expected, "{text:?}");
    }
}

#[test]
fn trivia_consumption_does_not_reuse_the_previous_token_start() {
    for text in [" ***\n\n", " ```\n aaa\n```\n\n", "   ---\n\n"] {
        let parsed = parse_intl_message(text, true);
        for token in parsed.cst.syntax().iter_tokens() {
            let (start, end) = token.source_position();
            assert_eq!(
                text.get(start..end),
                Some(token.text()),
                "{text:?}: {token:?}"
            );
        }
        assert_eq!(parsed.cst.syntax().source_position(), (0, text.len()));
    }
}

#[test]
fn code_block_line_endings_exclude_indentation_and_verbatim_text() {
    for ending in ["\n", "\r\n", "\r"] {
        let text = format!("    first{ending}    second{ending}{ending}");
        let parsed = parse_intl_message(&text, true);
        let tokens: Vec<_> = parsed.cst.syntax().iter_tokens().collect();
        let code: Vec<_> = tokens
            .iter()
            .filter(|token| token.kind() == K::VERBATIM_LINE)
            .map(|token| (token.text(), token.source_position()))
            .collect();
        let second_start = 13 + ending.len();
        assert_eq!(
            code,
            [
                ("first", (4, 9)),
                ("second", (second_start, second_start + 6))
            ],
            "{ending:?}"
        );
        let line_endings: Vec<_> = tokens
            .iter()
            .filter(|token| token.kind() == K::LINE_ENDING)
            .map(|token| (token.text(), token.source_position()))
            .collect();
        assert_eq!(
            line_endings,
            [
                (ending, (9, 9 + ending.len())),
                (ending, (second_start + 6, second_start + 6 + ending.len())),
                (ending, (second_start + 6 + ending.len(), text.len())),
            ],
            "{ending:?}"
        );
    }
}
