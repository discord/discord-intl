use crate::util::visitors::pound_finder::IcuPoundFinder;
use crate::DiagnosticFix;
use discord_intl_markdown::{IcuPlural, VisitWith};

pub(crate) fn replace_plural_with_select(plural: &IcuPlural) -> Vec<DiagnosticFix> {
    // If any of the plural arms contain a `#`, they cannot be converted to a `select` because it
    // does not set the current plural value. Technically it can work for a select inside another
    // plural, but that is not a case worth linting for now.
    let mut pound_finder = IcuPoundFinder::new();
    plural.visit_children_with(&mut pound_finder);
    if pound_finder.has_pound() {
        return vec![];
    }

    // Exact selectors become plain options without their `=`. The lexer reads a single
    // character as an option on its own, so only `=0` through `=9` stay one option, and anything
    // longer, like `=10` or `=-1`, would no longer parse as a `select`.
    let mut fixes = vec![];
    for arm in plural.arms().children() {
        if !arm.is_exact_selector() {
            continue;
        }
        let selector = arm.selector_token();
        let option = &selector.text()[1..];
        if !(option.len() == 1 && option.as_bytes()[0].is_ascii_digit()) {
            return vec![];
        }
        fixes.push(DiagnosticFix::replace_token(&selector, option));
    }

    fixes.push(DiagnosticFix::replace_token(
        &plural.format_token(),
        "select",
    ));

    fixes
}
