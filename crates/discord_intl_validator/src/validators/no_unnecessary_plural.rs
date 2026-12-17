use crate::diagnostic::{DiagnosticName, ValueDiagnostic};
use crate::macros::cst_validation_rule;
use crate::util::fix_scope::FixScope;
use crate::util::visitors::pound_finder::IcuPoundFinder;
use crate::{DiagnosticCategory, DiagnosticFix};
use discord_intl_markdown::{
    AnyIcuExpression, Icu, IcuPlural, IcuPluralArm, IcuPound, SyntaxKind, SyntaxNode, Visit,
    VisitWith,
};
use discord_intl_markdown_syntax::{EqIgnoreSpan, Syntax};

cst_validation_rule!(NoUnnecessaryPlural);

impl Visit for NoUnnecessaryPlural {
    // Need to use `visit_icu` because we want to capture the outer `{}`, which are part of the
    // `Icu` node rather than the inner ICU expression itself.
    fn visit_icu(&mut self, icu_node: &Icu) {
        icu_node.visit_children_with(self);
        let node = match icu_node.value() {
            AnyIcuExpression::IcuPlural(plural) => plural,
            _ => return,
        };
        // Comparing the arms and finding pounds read the plural again, which for nested plurals
        // grows faster than the size of the message.
        if !crate::budget::charge(2 * node.syntax().text_len() as usize) {
            return;
        }

        // If the `other` arm isn't specified, it's technically an error, but we can't guarantee
        // that all cases will be covered, so the plural can't be undoubtably unnecessary.
        let Some(other_arm) = node.other_arm() else {
            return;
        };

        // If the plural expression contains a pound, it'll need to be replaced with a plain ICU
        // number expression.
        let pounds = {
            let mut finder = IcuPoundFinder::new();
            other_arm.visit_children_with(&mut finder);
            finder
        };

        let are_all_identical = node
            .arms()
            .children()
            .all(|arm| arm.value().eq_ignore_span(&other_arm.value()));
        if !are_all_identical {
            return;
        }

        let fixes = self.context.fixes().map_or(vec![], |scope| {
            removal_fixes(scope, icu_node, &node, &other_arm, pounds.instances())
                .unwrap_or_default()
        });

        self.context.report(ValueDiagnostic {
            name: DiagnosticName::NoUnnecessaryPlural,
            span: Some(icu_node.syntax().source_position()),
            category: DiagnosticCategory::Suspicious,
            description: String::from(
                "All options in this plural are identical, it can be safely removed.",
            ),
            help: None,
            fixes,
        });
    }
}

/// Builds the fixes that replace the plural with the content of its `other` arm, or returns `None`
/// when that content could join with the text around it into different syntax.
fn removal_fixes(
    scope: &FixScope,
    icu_node: &Icu,
    plural: &IcuPlural,
    other_arm: &IcuPluralArm,
    pounds: &[IcuPound],
) -> Option<Vec<DiagnosticFix>> {
    let (icu_start, icu_end) = icu_node.syntax().source_position();
    let content = other_arm.value().content();
    let (other_start, other_end) = content.syntax().source_position();

    if !is_self_contained(content.syntax()) {
        return None;
    }
    // Once the plural is gone, the text before and after it meets the content, and the text around
    // each pound meets the `{name, number}` that replaces it.
    let pound_replacement = format!("{{{name}, number}}", name = plural.ident_token().text());
    let mut segments = vec![scope.text((0, icu_start)).as_bytes()];
    let mut cursor = other_start;
    for pound in pounds {
        let (start, end) = pound.syntax().source_position();
        segments.push(scope.text((cursor, start)).as_bytes());
        segments.push(pound_replacement.as_bytes());
        cursor = end;
    }
    segments.push(scope.text((cursor, other_end)).as_bytes());
    segments.push(scope.text((icu_end, scope.text_len())).as_bytes());
    if (1..segments.len()).any(|seam| joins(&segments[..seam], &segments[seam..])) {
        return None;
    }
    // With block syntax, the start of a line decides what kind of block it is. A plural at the start
    // of a line can only be replaced by text that starts a paragraph just like its brace did, and
    // no line breaks can be removed with the plural.
    let line_start = first_bytes(&segments[1..])[0];
    if (scope.has_blocks() && scope.starts_line(icu_start) && !starts_paragraph(line_start))
        || scope.removal_joins_lines((icu_start, other_start))
        || scope.removal_joins_lines((other_end, icu_end))
    {
        return None;
    }

    let mut fixes = Vec::with_capacity(pounds.len() + 2);
    for pound in pounds {
        fixes.push(DiagnosticFix::replace_node(
            pound.syntax(),
            &pound_replacement,
        ));
    }
    fixes.push(DiagnosticFix::remove_text((icu_start, other_start)));
    fixes.push(DiagnosticFix::remove_text((other_end, icu_end)));
    Some(fixes)
}

/// Returns true when `content` is only plain text, emphasis, ICU expressions and pounds on a single
/// line. Code spans, links and other syntax inside a plural arm are closed by the arm, but could
/// pair with text around the plural once it is removed.
fn is_self_contained(content: &SyntaxNode) -> bool {
    let mut pending = vec![content];
    while let Some(node) = pending.pop() {
        for child in node.children() {
            if let Some(child) = child.as_node() {
                match child.kind() {
                    SyntaxKind::ICU | SyntaxKind::ICU_POUND => {}
                    SyntaxKind::INLINE_CONTENT
                    | SyntaxKind::TEXT_SPAN
                    | SyntaxKind::EMPHASIS
                    | SyntaxKind::STRONG
                    | SyntaxKind::STRIKETHROUGH => pending.push(child),
                    _ => return false,
                }
            } else if let Some(token) = child.as_token() {
                let is_plain = matches!(
                    token.kind(),
                    SyntaxKind::TEXT
                        | SyntaxKind::WHITESPACE
                        | SyntaxKind::QUOTE
                        | SyntaxKind::DOUBLE_QUOTE
                        | SyntaxKind::COMMA
                        | SyntaxKind::COLON
                        | SyntaxKind::EQUAL
                        | SyntaxKind::MINUS
                        | SyntaxKind::HASH
                        | SyntaxKind::STAR
                        | SyntaxKind::UNDER
                        | SyntaxKind::TILDE
                        | SyntaxKind::AMPER
                        | SyntaxKind::HTML_ENTITY
                        | SyntaxKind::DEC_CHAR_REF
                        | SyntaxKind::HEX_CHAR_REF
                        | SyntaxKind::ESCAPED
                        | SyntaxKind::EXCLAIM
                ) || (token.kind() == SyntaxKind::PUNCTUATION_RUN
                    && token.text().bytes().all(|byte| byte == b'~'));
                if !is_plain || has_line_break(token.full_text()) {
                    return false;
                }
            }
        }
    }
    true
}

/// Returns true when the text in `left` followed by the text in `right` lexes differently than each
/// on its own: `!!{` across the seam opens an unsafe ICU expression, backticks join into a longer
/// run that closes different code spans, `![` turns a link into an image, and two line breaks turn
/// on block syntax for the whole message. A `}!!` across the seam is not checked, since a brace
/// that closes a nested expression is never read as the end of an unsafe one.
fn joins(left: &[&[u8]], right: &[&[u8]]) -> bool {
    let [before_last, last] = last_bytes(left);
    let [first, after_first] = first_bytes(right);
    let opens_unsafe_icu = [before_last, last, first] == [Some(b'!'), Some(b'!'), Some(b'{')]
        || [last, first, after_first] == [Some(b'!'), Some(b'!'), Some(b'{')];
    opens_unsafe_icu
        || matches!(
            (last, first),
            (Some(b'`'), Some(b'`')) | (Some(b'!'), Some(b'[')) | (Some(b'\n'), Some(b'\n'))
        )
}

/// The first two bytes of the text in `segments`.
fn first_bytes(segments: &[&[u8]]) -> [Option<u8>; 2] {
    let mut bytes = segments.iter().flat_map(|segment| segment.iter().copied());
    [bytes.next(), bytes.next()]
}

/// The last two bytes of the text in `segments`.
fn last_bytes(segments: &[&[u8]]) -> [Option<u8>; 2] {
    let mut bytes = segments
        .iter()
        .rev()
        .flat_map(|segment| segment.iter().rev().copied());
    let last = bytes.next();
    [bytes.next(), last]
}

/// Returns true when a line starting with `byte` is plain paragraph text with block syntax, like a
/// line starting with an ICU brace.
fn starts_paragraph(byte: Option<u8>) -> bool {
    byte.is_some_and(|byte| byte == b'{' || byte.is_ascii_alphabetic() || !byte.is_ascii())
}

fn has_line_break(text: &str) -> bool {
    text.contains(['\n', '\r'])
}
