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
