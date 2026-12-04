use discord_intl_markdown::{format, parse_intl_message};

#[test]
fn crlf_paragraph_boundaries_do_not_split_line_endings() {
    for (input, normalized) in [
        ("Hello\r\n\nWorld", "Hello\n\nWorld"),
        ("Hello\r\n\r\nWorld", "Hello\n\nWorld"),
        ("# Hello\r\n\r\nWorld", "# Hello\n\nWorld"),
    ] {
        let actual = parse_intl_message(input, true).as_compiled();
        let expected = parse_intl_message(normalized, true).as_compiled();
        assert_eq!(format::to_html(&actual), format::to_html(&expected));
    }
    let input = format!(
        "{}{{v, select,}}{}\r\n\n ",
        "{v,select,e{".repeat(8),
        "}}".repeat(8)
    );
    let start = std::time::Instant::now();
    parse_intl_message(&input, true);
    assert!(start.elapsed() < std::time::Duration::from_secs(2));
}

#[test]
fn truncated_line_endings_and_autolinks_do_not_read_past_eof() {
    for input in ["Hello {name}\r", "Hello\r", "\r", "<bc", "<bc@", "<bc@d"] {
        for blocks in [false, true] {
            parse_intl_message(input, blocks);
        }
    }
}

#[test]
fn unterminated_link_titles_end_at_eof() {
    for input in [
        "[a](https://x.com \"x",
        "[a](https://x.com 'x",
        "[a](https://x.com (x",
    ] {
        for blocks in [false, true] {
            let start = std::time::Instant::now();
            parse_intl_message(input, blocks);
            assert!(start.elapsed() < std::time::Duration::from_secs(2));
        }
    }
}
