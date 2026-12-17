use discord_intl_markdown::{
    format, parse_intl_message, FromSyntax, LinkResource, SyntaxKind, SyntaxNode,
};
use discord_intl_markdown_syntax::Syntax;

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
fn carriage_returns_after_whitespace_end_the_line() {
    for (input, normalized) in [
        ("a \r\nb", "a \nb"),
        ("a \rb", "a \nb"),
        ("a  \rb", "a  \nb"),
        ("a\t\rb", "a\t\nb"),
        (", \r_!_", ", \n_!_"),
        ("[ \r]()", "[ \n]()"),
    ] {
        for blocks in [false, true] {
            let actual = parse_intl_message(input, blocks).as_compiled();
            let expected = parse_intl_message(normalized, blocks).as_compiled();
            assert_eq!(
                format::to_html(&actual),
                format::to_html(&expected),
                "{input:?}"
            );
        }
    }
}

#[test]
fn braces_at_the_start_of_a_line_are_content() {
    for (input, html) in [
        ("} \n=", "<h1>}</h1>"),
        ("}  \n-", "<h2>}</h2>"),
        ("}    x", "<p>}    x</p>"),
        ("a\n\n{    x", "<p>a</p>\n<p>{    x</p>"),
    ] {
        let document = parse_intl_message(input, true);
        assert_eq!(format::to_html(&document.as_compiled()), html, "{input:?}");
    }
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

#[test]
fn unclosed_inline_spans_end_at_setext_heading_content() {
    for (input, html) in [
        ("`\n=\n\n", "<h1>`</h1>"),
        ("- ```\n=\n\n", "<h1>- ```</h1>"),
        ("> ```\n-\n\n", "<h2>&gt; ```</h2>"),
        ("a\n\n- ```\n=", "<p>a</p>\n<h1>- ```</h1>"),
        ("[a](b\n=\n\n", "<h1>[a](b</h1>"),
        ("[a](b \"x\n=\n\n", "<h1>[a](b &quot;x</h1>"),
        ("[a](b (x\n-\n\n", "<h2>[a](b (x</h2>"),
        ("`a`\n=\n\n", "<h1><code>a</code></h1>"),
    ] {
        let actual = parse_intl_message(input, true).as_compiled();
        assert_eq!(format::to_html(&actual), html, "{input:?}");
    }
}

#[test]
fn icu_exact_selectors_at_eof_do_not_read_past_eof() {
    for input in ["{=", "{\n=", "{a, plural, =", "{a, plural, =-"] {
        let inline = parse_intl_message(input, false).as_compiled();
        assert_eq!(format::to_html(&inline), input, "{input:?}");
        let block = parse_intl_message(input, true).as_compiled();
        assert_eq!(
            format::to_html(&block),
            format!("<p>{input}</p>"),
            "{input:?}"
        );
    }
}

#[test]
fn unclosed_icu_in_atx_heading_ends_at_eof() {
    for (input, html) in [
        ("# {", "<h1>{</h1>"),
        ("a\n\n# {", "<p>a</p>\n<h1>{</h1>"),
        ("# {\n=", "<h1>{\n=</h1>"),
        ("# {\n\n ", "<h1>{\n\n</h1>"),
        ("# {\n \n\t", "<h1>{\n\n</h1>"),
    ] {
        let actual = parse_intl_message(input, true).as_compiled();
        assert_eq!(format::to_html(&actual), html, "{input:?}");
    }
}

#[test]
fn indented_empty_atx_headings_stay_within_the_line() {
    for (input, html) in [
        (" #\n", "<h1></h1>"),
        (" ##\n", "<h2></h2>"),
        ("a\n\n #\n", "<p>a</p>\n<h1></h1>"),
        ("  # a #\n", "<h1>a</h1>"),
    ] {
        let actual = parse_intl_message(input, true).as_compiled();
        assert_eq!(format::to_html(&actual), html, "{input:?}");
    }
}

#[test]
fn unclosed_icu_styles_end_at_eof() {
    for input in [
        "a {a, number, x",
        "{a, date, x",
        "{a, time, {x",
        "{a, number, {x}",
        "{a, number,{a, number,",
    ] {
        let inline = parse_intl_message(input, false).as_compiled();
        assert_eq!(format::to_html(&inline), input, "{input:?}");
        let block = parse_intl_message(&format!("a\n\n{input}"), true).as_compiled();
        assert_eq!(
            format::to_html(&block),
            format!("<p>a</p>\n<p>{input}</p>"),
            "{input:?}"
        );
    }
}

#[test]
fn icu_styles_end_at_the_end_of_their_block() {
    // The unclosed ICU is kept as text, the same as when its opening brace is escaped.
    for input in [
        "{t,time,`\n\n```}\n ",
        "{t,time,`\n\n```}",
        "{t,time,x\n\n# }\n ",
    ] {
        let actual = format::to_html(&parse_intl_message(input, true).as_compiled());
        let escaped = format!("\\{}", input);
        let expected = format::to_html(&parse_intl_message(&escaped, true).as_compiled());
        assert_eq!(actual, expected, "{input:?}");
    }
}

#[test]
fn ampersands_at_eof_stay_literal() {
    for input in [
        "&",
        "a &",
        "a &amp",
        "&a1",
        "# a &",
        "[a](&",
        "{a, select, other {&",
    ] {
        let escaped = input.replace('&', "\\&");
        for blocks in [false, true] {
            let actual = parse_intl_message(input, blocks).as_compiled();
            let expected = parse_intl_message(&escaped, blocks).as_compiled();
            assert_eq!(
                format::to_html(&actual),
                format::to_html(&expected),
                "{input:?}"
            );
        }
    }
}

#[test]
fn icu_double_colons_at_eof_stay_literal() {
    for input in ["{a::", "a {a::", "{a, number, ::", "{a::ツ}", "{a::}"] {
        let escaped = input.replace('{', "\\{");
        for blocks in [false, true] {
            let actual = parse_intl_message(input, blocks).as_compiled();
            let expected = parse_intl_message(&escaped, blocks).as_compiled();
            assert_eq!(
                format::to_html(&actual),
                format::to_html(&expected),
                "{input:?}"
            );
        }
    }
}

#[test]
fn whitespace_inside_link_resources_counts_toward_the_link() {
    for (input, html) in [
        (
            "*[a](b \"t\")* x",
            "<em><a href=\"b\" title=\"t\">a</a></em> x",
        ),
        ("~[](b \"\")~ x", "<del><a href=\"b\"></a></del> x"),
        ("*[a]( b )* x", "<em><a href=\"b\">a</a></em> x"),
        ("*[a]({u} )* x", "<em><a href=\"{u}\">a</a></em> x"),
        ("$[[](b \"\")](x)", "<a href=\"x\"><a href=\"b\"></a></a>"),
    ] {
        let document = parse_intl_message(input, false);
        assert_eq!(format::to_html(&document.as_compiled()), html, "{input:?}");
    }

    let link = "[a](b \"t\" )";
    let document = parse_intl_message(&format!("*{link}*"), false);
    let node = find_node(document.cst.syntax(), SyntaxKind::LINK).unwrap();
    assert_eq!(node.text_len() as usize, link.len());
}

#[test]
fn line_breaks_before_link_destinations_stay_out_of_the_resource() {
    for (input, same_as) in [
        ("[a](\nhttps://x.com)", "[a](https://x.com)"),
        ("[a]( \n  https://x.com)", "[a](https://x.com)"),
        ("[a](\nhttps://x.com \"t\")", "[a](https://x.com \"t\")"),
        ("[a](\n{url})", "[a]({url})"),
        ("[a](\n)", "[a]()"),
        ("![a](\nhttps://x.com)", "![a](https://x.com)"),
    ] {
        for blocks in [false, true] {
            let document = parse_intl_message(input, blocks);
            let resource = find_node(document.cst.syntax(), SyntaxKind::LINK_RESOURCE);
            let resource = LinkResource::from_syntax(resource.expect(input));
            resource.title();
            resource.r_paren_token();
            let actual = format::to_html(&document.as_compiled());
            let expected = format::to_html(&parse_intl_message(same_as, blocks).as_compiled());
            assert_eq!(actual, expected, "{input:?}");
        }
    }
}

fn find_node(root: &SyntaxNode, kind: SyntaxKind) -> Option<SyntaxNode> {
    let mut stack = vec![root.clone()];
    while let Some(node) = stack.pop() {
        if node.kind() == kind {
            return Some(node);
        }
        stack.extend(
            node.children()
                .iter()
                .filter_map(|child| child.as_node().cloned()),
        );
    }
    None
}
