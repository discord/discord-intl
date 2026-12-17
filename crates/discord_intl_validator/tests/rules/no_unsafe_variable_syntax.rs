use super::{unparsed_braces, Rng};
use crate::harness;
use discord_intl_database_core::{FilePosition, MessageValue, SourceOffsetList};
use discord_intl_markdown::{SyntaxKind, SyntaxNode};
use discord_intl_markdown_syntax::Syntax;
use discord_intl_validator::validators::NoUnsafeVariableSyntax;
use discord_intl_validator::{apply_fixes, DiagnosticName, ValueDiagnostic};

fn validate(content: &str) -> Vec<ValueDiagnostic> {
    let message = harness::define_single_message("MESSAGE_KEY", content);
    harness::validate_with(&message, NoUnsafeVariableSyntax::new("en-US".into())).unwrap_or(vec![])
}

macro_rules! assert_has_diagnostic {
    ($diagnostics:expr, $span:tt) => {{
        let diagnostics = &$diagnostics;
        let name = DiagnosticName::NoUnsafeVariableSyntax;
        let span = $span;
        assert_eq!(
            harness::has_matching_diagnostic(diagnostics, name, span),
            true,
            "Did not find matching diagnostic {name}({span:?}) in {diagnostics:#?}"
        );
    }};
}

#[test]
fn plain_variable() {
    assert_eq!(validate("{foo}").len(), 0);
    assert_eq!(validate("hello, {user}").len(), 0);
    assert_eq!(validate("{user} is here").len(), 0);
}

#[test]
fn ambiguous_writing() {
    assert_eq!(validate("{user}!!").len(), 0);
    assert_eq!(validate("!!{user}").len(), 0);
    assert_eq!(validate("!{user}!").len(), 0);
    assert_eq!(validate("!{user}!!!").len(), 0);
    assert_eq!(validate("hi!! {user}!!").len(), 0);
}

#[test]
fn unsafe_at_start() {
    let diagnostics = validate("!!{user}!! is here");
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (0, 10));
}

#[test]
fn unsafe_at_end() {
    let diagnostics = validate("hello, !!{user}!!");
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (7, 17));
}

#[test]
fn unsafe_only() {
    let diagnostics = validate("!!{user}!!");
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (0, 10));
}

#[test]
fn multiple_within_message() {
    let diagnostics = validate("!!{user}!! is also !!{otherUser}!!");
    assert_eq!(diagnostics.len(), 2);
    assert_has_diagnostic!(diagnostics, (0, 10));
    assert_has_diagnostic!(diagnostics, (19, 34));
}

#[test]
fn other_types() {
    let diagnostics = validate("!!{now, time}!! !!{today, number}!!");
    assert_eq!(diagnostics.len(), 2);
    assert_has_diagnostic!(diagnostics, (0, 15));
    assert_has_diagnostic!(diagnostics, (16, 35));
}

#[test]
fn plural() {
    let diagnostics = validate("!!{count, plural, one {foo} other {bar}}!!");
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (0, 42));
}

#[test]
fn inside_plural() {
    let diagnostics = validate("{count, plural, one {!!{user}!! hi} other {bar}}");
    assert_eq!(diagnostics.len(), 1);
    assert_has_diagnostic!(diagnostics, (21, 31));
}

/// Validates `content` as it is, without going through a source file format.
fn validate_content(content: &str) -> Vec<ValueDiagnostic> {
    let message = MessageValue::from_raw(
        content,
        FilePosition::fake_default(),
        SourceOffsetList::default(),
    );
    harness::validate_with(&message, NoUnsafeVariableSyntax::new("en-US".into())).unwrap_or(vec![])
}

/// The content after applying the fixes of each diagnostic on its own, or `None` for diagnostics
/// without fixes.
fn fixed(content: &str) -> Vec<Option<String>> {
    let mut diagnostics = validate_content(content);
    diagnostics.sort_by_key(|diagnostic| diagnostic.span);
    diagnostics
        .iter()
        .map(|diagnostic| {
            (!diagnostic.fixes.is_empty()).then(|| apply_fixes(content, &diagnostic.fixes))
        })
        .collect()
}

#[test]
fn fix_removes_markers() {
    assert_eq!(fixed("hello, !!{user}!!"), [Some("hello, {user}".into())]);
    assert_eq!(fixed("a!!{b}!!c"), [Some("a{b}c".into())]);
    assert_eq!(fixed("!!!{a}!!!"), [Some("!{a}!".into())]);
    assert_eq!(fixed("!!{a}!!!!"), [Some("{a}!!".into())]);
    assert_eq!(
        fixed("!!{a}!!!!{b}!!"),
        [Some("{a}!!{b}!!".into()), Some("!!{a}!!{b}".into())]
    );
    assert_eq!(fixed("!!{a}!!!{b}!!"), [Some("{a}!{b}!!".into())]);
    assert_eq!(fixed("\\\\!!{a}!!"), [Some("\\\\{a}".into())]);
    assert_eq!(fixed("![!!{name}!!](x)"), [Some("![{name}](x)".into())]);
    assert_eq!(
        fixed("!!{a}!! !!{b}!!"),
        [Some("{a} !!{b}!!".into()), Some("!!{a}!! {b}".into())]
    );
    assert_eq!(
        fixed("{count, plural, one {!!{user}!! hi} other {bar}}"),
        [Some("{count, plural, one {{user} hi} other {bar}}".into())]
    );
    assert_eq!(
        fixed("!!{n, select, other {!!{a}!!}}!!"),
        [
            Some("{n, select, other {!!{a}!!}}".into()),
            Some("!!{n, select, other {{a}}}!!".into()),
        ]
    );
}

#[test]
fn no_fix_when_removing_markers_changes_the_parse() {
    // `!!{name}` is an unclosed unsafe opener rather than literal `!!` and a variable.
    assert_eq!(fixed("!!!!{name}!!"), [None]);
    assert_eq!(
        fixed("a!!!!{name}!! !!{b}!!"),
        [None, Some("a!!!!{name}!! {b}".into())]
    );
    // Removing the markers completes the select, which previously failed to parse.
    assert_eq!(fixed("{n, select, other !!{name}!!}"), [None]);
    assert_eq!(fixed("!!{a}!! {"), [None]);
    // The `!!` after a variable that is not unsafe is text.
    assert_eq!(fixed("{a}!!!!{b}!!"), [None]);
    assert_eq!(
        fixed("!!{a}!!!!!!{b}!!"),
        [Some("{a}!!!!{b}!!".into()), None]
    );
}

const PIECES: &[&str] = &[
    "a",
    " ",
    "\n",
    "\n\n",
    "!",
    "!!",
    "!!!",
    "\\",
    "'",
    "`",
    "*",
    "_",
    "~~",
    "[",
    "](x)",
    "![",
    "$[",
    "{",
    "}",
    "{a}",
    "!!{",
    "}!!",
    "!!{a}!!",
    "{n, select, other {",
    "{n, select, other ",
    "{n, select, other {}",
    "{n, plural, one {#} other {",
    "}}",
    "    ",
    "# ",
    "```\n",
];

/// The kinds of the nodes and tokens of the parsed `content`, reading unsafe braces as plain braces
/// and skipping `!`, so that removing markers keeps it the same.
fn parse_shape(content: &str) -> Vec<SyntaxKind> {
    fn push(node: &SyntaxNode, out: &mut Vec<SyntaxKind>) {
        out.push(node.kind());
        for child in node.children() {
            if let Some(child) = child.as_node() {
                push(child, out);
            } else if let Some(token) = child.as_token() {
                match token.kind() {
                    SyntaxKind::EXCLAIM => {}
                    SyntaxKind::UNSAFE_LCURLY => out.push(SyntaxKind::LCURLY),
                    SyntaxKind::UNSAFE_RCURLY => out.push(SyntaxKind::RCURLY),
                    kind => out.push(kind),
                }
            }
        }
        out.push(SyntaxKind::TOMBSTONE);
    }
    let message = MessageValue::from_raw(
        content,
        FilePosition::fake_default(),
        SourceOffsetList::default(),
    );
    let mut shape = vec![];
    push(message.parsed.syntax(), &mut shape);
    shape
}

/// Removing the markers of an unsafe variable never changes how the rest of the message parses,
/// and never leaves a brace that fails to parse where there was none before.
#[test]
fn marker_fixes_never_add_unparsed_braces() {
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let mut checked = 0;
    for _ in 0..12000 {
        let mut content = String::new();
        for _ in 0..1 + rng.below(6) {
            content.push_str(rng.pick(PIECES));
        }
        let before = unparsed_braces(&content);
        for diagnostic in validate_content(&content) {
            if diagnostic.fixes.is_empty() {
                continue;
            }
            let fixed = apply_fixes(&content, &diagnostic.fixes);
            assert!(
                unparsed_braces(&fixed) <= before,
                "{content:?} -> {fixed:?}"
            );
            assert_eq!(
                parse_shape(&fixed),
                parse_shape(&content),
                "{content:?} -> {fixed:?}"
            );
            checked += 1;
        }
    }
    assert!(checked > 400, "{checked}");
}
