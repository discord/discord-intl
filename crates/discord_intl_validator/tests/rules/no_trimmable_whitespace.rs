use super::{unparsed_braces, Rng};
use discord_intl_database_core::{FilePosition, MessageValue, SourceOffsetList};
use discord_intl_validator::validators::validator::Validator;
use discord_intl_validator::validators::NoTrimmableWhitespace;
use discord_intl_validator::{apply_fixes, DiagnosticName, ValueDiagnostic};

fn validate(content: &str) -> Vec<ValueDiagnostic> {
    let message = MessageValue::from_raw(
        content,
        FilePosition::fake_default(),
        SourceOffsetList::default(),
    );
    NoTrimmableWhitespace::new("en-US".into())
        .validate_raw(&message)
        .unwrap_or_default()
}

/// Returns the message content after applying the fixes of its only diagnostic, or `None` when
/// that diagnostic has no fixes.
fn fixed(content: &str) -> Option<String> {
    let diagnostics = validate(content);
    assert_eq!(diagnostics.len(), 1, "{content:?}: {diagnostics:#?}");
    assert_eq!(diagnostics[0].name, DiagnosticName::NoTrimmableWhitespace);
    let fixes = &diagnostics[0].fixes;
    let mut spans: Vec<_> = fixes.iter().map(|fix| fix.source_span).collect();
    spans.sort();
    for pair in spans.windows(2) {
        assert!(
            pair[0].1 <= pair[1].0,
            "{content:?}: overlapping fixes {spans:?}"
        );
    }
    (!fixes.is_empty()).then(|| apply_fixes(content, fixes))
}

#[test]
fn no_surrounding_whitespace() {
    assert_eq!(validate("hello").len(), 0);
    assert_eq!(validate("hello world").len(), 0);
    assert_eq!(validate("").len(), 0);
}

#[test]
fn trims_start_and_end() {
    assert_eq!(fixed("  hello").as_deref(), Some("hello"));
    assert_eq!(fixed("hello  ").as_deref(), Some("hello"));
    assert_eq!(fixed(" hello ").as_deref(), Some("hello"));
    assert_eq!(fixed("\thello\n").as_deref(), Some("hello"));
}

#[test]
fn whitespace_only_message_has_one_fix() {
    for content in [" ", "  ", "\n", " \t\n "] {
        let diagnostics = validate(content);
        assert_eq!(diagnostics[0].fixes.len(), 1, "{content:?}");
        assert_eq!(fixed(content).as_deref(), Some(""), "{content:?}");
    }
}

#[test]
fn keeps_whitespace_that_blocks_depend_on() {
    for content in [
        "```\n}\n\n",
        "    }\n\n",
        "# foo\n\n",
        "***\n\n",
        "  ```\n  foo\n  ```\n\nx",
        "\n\n```\n}",
        "\n\n# foo",
        "    }\n\nfoo  ",
        "a\n\nb  ",
        "a\n```\n}\n\n",
        "a\n# b\n\n",
    ] {
        assert_eq!(fixed(content), None, "{content:?}");
    }
}

#[test]
fn removes_the_blank_lines_around_a_single_paragraph() {
    assert_eq!(fixed("foo\n\n").as_deref(), Some("foo"));
    assert_eq!(fixed(" \n\n a \n\n ").as_deref(), Some("a"));
    assert_eq!(fixed("\n\n**{name}**").as_deref(), Some("**{name}**"));
    assert_eq!(fixed("$[a](b)\n\n").as_deref(), Some("$[a](b)"));
}

#[test]
fn trims_only_the_start_of_messages_with_other_blocks() {
    assert_eq!(fixed("  a\n\nb\n\n").as_deref(), Some("a\n\nb\n\n"));
    assert_eq!(fixed("\n\na\n\nb").as_deref(), Some("a\n\nb"));
    assert_eq!(fixed("  # a\n\nb").as_deref(), Some("# a\n\nb"));
    assert_eq!(fixed("\n\n# a\n\nb").as_deref(), Some("# a\n\nb"));
}

#[test]
fn trims_inline_content() {
    assert_eq!(fixed("foo  \n").as_deref(), Some("foo"));
    assert_eq!(fixed("  \nfoo").as_deref(), Some("foo"));
    assert_eq!(fixed("    }").as_deref(), Some("}"));
    assert_eq!(fixed("```\n}\n").as_deref(), Some("```\n}"));
    assert_eq!(
        fixed("{a, select, other {x}} ").as_deref(),
        Some("{a, select, other {x}}")
    );
}

#[test]
fn removes_a_trailing_backslash_line_break() {
    assert_eq!(fixed("a\\\n").as_deref(), Some("a"));
    assert_eq!(fixed("a \\\n\\\n ").as_deref(), Some("a"));
    assert_eq!(fixed("a\\\\\n").as_deref(), Some("a\\\\"));
    assert_eq!(fixed(" \\\n").as_deref(), Some(""));
    assert_eq!(fixed("\\\n").as_deref(), Some(""));
}

const WHITESPACE: &[&str] = &[
    " ", "  ", "    ", "\t", "\n", "\n\n", " \n", "\r\n", "\n \n", "\n\n  ", "\n    ",
];
const CONTENT: &[&str] = &[
    "a",
    "b c",
    "}",
    "{",
    "{a}",
    "{n, plural, one {x} other {y}}",
    "{a, select, other {",
    "}}",
    "'{'",
    "```",
    "```\n",
    "~~~",
    "`",
    "# ",
    "***",
    "---",
    "===",
    "\\",
    "*",
    "**",
    "_",
    "[",
    "](x)",
    "![",
    "$[",
    "!!{a}!!",
    "!!{",
    "}!!",
    "\n",
    "\n\n",
    "  ",
    "    ",
    "\n    ",
    "\n```",
    "\n# ",
    "\n===",
    "x  \n",
    "x\\\n",
];

/// Applying any of the offered whitespace removals, alone or together, never leaves a brace that
/// fails to parse where there was none before.
#[test]
fn whitespace_fixes_never_add_unparsed_braces() {
    let mut rng = Rng(0x2545F4914F6CDD1D);
    let mut block_paragraph_fixes = 0;
    for _ in 0..4000 {
        let mut content = String::new();
        for _ in 0..rng.below(3) {
            content.push_str(rng.pick(WHITESPACE));
        }
        for _ in 0..1 + rng.below(4) {
            content.push_str(rng.pick(CONTENT));
        }
        for _ in 0..rng.below(3) {
            content.push_str(rng.pick(WHITESPACE));
        }
        let Some(diagnostic) = validate(&content).pop() else {
            continue;
        };
        let before = unparsed_braces(&content);
        let fixes = &diagnostic.fixes;
        for mask in 1..1u32 << fixes.len() {
            let chosen: Vec<_> = (0..fixes.len())
                .filter(|index| mask & (1 << index) != 0)
                .map(|index| fixes[index].clone())
                .collect();
            let fixed = apply_fixes(&content, &chosen);
            assert!(
                unparsed_braces(&fixed) <= before,
                "{content:?} -> {fixed:?}"
            );
            if content.contains("\n\n") && !fixed.contains("\n\n") {
                block_paragraph_fixes += 1;
            }
        }
    }
    assert!(block_paragraph_fixes > 100, "{block_paragraph_fixes}");
}
