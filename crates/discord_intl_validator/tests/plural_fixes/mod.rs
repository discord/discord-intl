//! Fixes from the plural rules edit ICU syntax, so applying one must never leave a brace that fails
//! to parse.

use crate::harness;
use discord_intl_database_core::key_symbol;
use discord_intl_validator::{
    apply_fixes, validate_message_value, validate_translation_value, DiagnosticFix, DiagnosticName,
};
use std::collections::HashMap;

const PLURAL_RULES: &[DiagnosticName] = &[
    DiagnosticName::NoAvoidableExactPlurals,
    DiagnosticName::NoInvalidPluralSelector,
    DiagnosticName::NoNonExhaustivePlurals,
    DiagnosticName::NoRepeatedPluralNames,
    DiagnosticName::NoRepeatedPluralOptions,
    DiagnosticName::NoUnnecessaryPlural,
];

fn unparsed_braces(content: &str) -> usize {
    validate_translation_value(&harness::raw_message(content), "en-US")
        .iter()
        .filter(|diagnostic| diagnostic.name == DiagnosticName::NoUnescapedIcuBraces)
        .count()
}

/// The fixes of each diagnostic that `rule` reports for `content`.
fn rule_fixes(content: &str, locale: &str, rule: DiagnosticName) -> Vec<Vec<DiagnosticFix>> {
    validate_message_value(&harness::raw_message(content), key_symbol(locale))
        .into_iter()
        .filter(|diagnostic| diagnostic.name == rule)
        .map(|diagnostic| diagnostic.fixes)
        .collect()
}

/// The result of applying each fix that `rule` offers for `content`.
fn fixed(content: &str, locale: &str, rule: DiagnosticName) -> Vec<String> {
    rule_fixes(content, locale, rule)
        .iter()
        .filter(|fixes| !fixes.is_empty())
        .map(|fixes| apply_fixes(content, fixes))
        .collect()
}

/// Asserts that `rule` still reports `content` but offers no fix, where applying the fix it used
/// to offer gave `unsafe_fix`.
fn assert_fix_withheld(content: &str, locale: &str, rule: DiagnosticName, unsafe_fix: &str) {
    assert!(
        unparsed_braces(unsafe_fix) > unparsed_braces(content),
        "{unsafe_fix:?} does not add unparsed braces to {content:?}"
    );
    let reported = rule_fixes(content, locale, rule);
    assert!(!reported.is_empty(), "{rule} no longer reports {content:?}");
    assert_eq!(
        fixed(content, locale, rule),
        Vec::<String>::new(),
        "{rule} offers a fix for {content:?}"
    );
}

#[test]
fn select_conversion_keeps_exact_options_parsing() {
    use DiagnosticName::*;
    let cases = [
        (
            "{n, plural, =0 {a} =01 {b}}",
            NoNonExhaustivePlurals,
            "{n, select, 0 {a} 01 {b}}",
        ),
        (
            "{n, plural, =0 {a} =-1 {b}}",
            NoNonExhaustivePlurals,
            "{n, select, 0 {a} -1 {b}}",
        ),
        (
            "{n, plural, =0 {a} =10 {b}}",
            NoNonExhaustivePlurals,
            "{n, select, 0 {a} 10 {b}}",
        ),
        (
            "{n, plural, =0 {a} =1 {b} =10 {c} other {d}}",
            NoAvoidableExactPlurals,
            "{n, select, 0 {a} 1 {b} 10 {c} other {d}}",
        ),
    ];
    for (content, rule, unsafe_fix) in cases {
        assert_fix_withheld(content, "en-US", rule, unsafe_fix);
    }

    assert_eq!(
        fixed(
            "{n, plural, =0 {a} =1 {b}}",
            "en-US",
            NoNonExhaustivePlurals
        ),
        vec!["{n, select, 0 {a} 1 {b}}"]
    );
}

#[test]
fn existing_unparsed_braces_withhold_fixes() {
    use DiagnosticName::*;
    assert_fix_withheld(
        "{n,plural,e{{n,plural,other{{}}#}}",
        "en-US",
        NoUnnecessaryPlural,
        "{n,plural,e{{#}}",
    );
    assert_fix_withheld(
        "{n,plural,e{{{n}}}",
        "en-US",
        NoRepeatedPluralNames,
        "{n,plural,e{{#}}",
    );

    let cases = [
        (
            "{n, plural, =0 {a} =1 {b}}",
            "en-US",
            NoNonExhaustivePlurals,
        ),
        (
            "{n, plural, =1 {# item} other {# items}}",
            "en-US",
            NoAvoidableExactPlurals,
        ),
        (
            "{n, plural, one {1 item} other {# items}}",
            "en-US",
            NoAvoidableExactPlurals,
        ),
        (
            "{n, plural, one {# item} other {# items}}",
            "ja",
            NoInvalidPluralSelector,
        ),
        (
            "{n, plural, one {a} other {a}}",
            "en-US",
            NoRepeatedPluralOptions,
        ),
        ("{n, plural, other {# items}}", "en-US", NoUnnecessaryPlural),
        (
            "{n, plural, other {{n} items}}",
            "en-US",
            NoRepeatedPluralNames,
        ),
        ("{a}=1 b!!{- , plural, }!!", "en-US", NoNonExhaustivePlurals),
    ];
    for (content, locale, rule) in cases {
        assert_eq!(
            fixed(content, locale, rule).len(),
            1,
            "{rule} offers no fix for {content:?}"
        );
        let stray = format!("}}{content}");
        assert_eq!(unparsed_braces(&stray), 1);
        assert!(!rule_fixes(&stray, locale, rule).is_empty());
        assert_eq!(
            fixed(&stray, locale, rule),
            Vec::<String>::new(),
            "{rule} offers a fix for {stray:?}"
        );
    }
}

#[test]
fn removed_plural_keeps_neighbors_apart() {
    let rule = DiagnosticName::NoUnnecessaryPlural;
    let cases = [
        ("!!!!{n, plural, other {#} }!!", "!!{n, number}"),
        ("{n, plural, other {!!#}}", "!!{n, number}"),
        ("x!{n, plural, other {!{a}}}", "x!!{a}"),
        ("``{n, plural, other {}}`{a`", "```{a`"),
        ("{b,plural,other{```{```}}`", "```{````"),
        (
            "{n, plural, other {a\n{c, plural, other {}}\n# b}}",
            "{n, plural, other {a\n\n# b}}",
        ),
        (
            "a\n{n, plural, other {}}\n    {c, select,\nother {d}}",
            "a\n\n    {c, select,\nother {d}}",
        ),
        (
            "a{n, plural, other {x\n}}\n    {c, select,\nother {d}}",
            "ax\n\n    {c, select,\nother {d}}",
        ),
    ];
    for (content, unsafe_fix) in cases {
        assert_fix_withheld(content, "en-US", rule, unsafe_fix);
    }

    assert_eq!(
        fixed("Wow!{count, plural, other {# items}}", "en-US", rule),
        vec!["Wow!{count, number} items"]
    );
    assert_eq!(
        fixed("a!{n, plural, other {x!}}!b", "en-US", rule),
        vec!["a!x!!b"]
    );
    assert_eq!(
        fixed("{n, plural, other {x!}}[a](b)", "en-US", rule),
        Vec::<String>::new()
    );
    assert_eq!(
        fixed("You have {count, plural, other {# items}}!", "en-US", rule),
        vec!["You have {count, number} items!"]
    );
    assert_eq!(
        fixed("a {n, plural, other {**x**}} b", "en-US", rule),
        vec!["a **x** b"]
    );
}

#[test]
fn block_structure_is_kept() {
    use DiagnosticName::*;
    assert_fix_withheld(
        "{a, select, other {\n\n# x}}{n, plural, other {y}\n}",
        "en-US",
        NoUnnecessaryPlural,
        "{a, select, other {\n\n# x}}y",
    );
    assert_fix_withheld(
        "{n, plural, other {}}\n    {c, select,\nother {d}}\n\ne",
        "en-US",
        NoUnnecessaryPlural,
        "\n    {c, select,\nother {d}}\n\ne",
    );
    assert_fix_withheld(
        "{a, select, other {\n\n# x}}{n, plural, one {y}\nother {y}}",
        "en-US",
        NoRepeatedPluralOptions,
        "{a, select, other {\n\n# x}}{n, plural, other {y}}",
    );
    assert_fix_withheld(
        "{n, plural, other {a\n{n} items}}\n\nb",
        "en-US",
        NoRepeatedPluralNames,
        "{n, plural, other {a\n# items}}\n\nb",
    );

    assert_eq!(
        fixed(
            "{n, plural, one {y} other {y}}\n\nb",
            "en-US",
            NoRepeatedPluralOptions
        ),
        vec!["{n, plural, other {y}}\n\nb"]
    );
    assert_eq!(
        fixed(
            "Title\n\n{count, plural, one {# item} other {# item}} left",
            "en-US",
            NoUnnecessaryPlural
        ),
        vec!["Title\n\n{count, number} item left"]
    );
    assert_eq!(
        fixed(
            "Title\n\n{n, plural, other {1. x}} y",
            "en-US",
            NoUnnecessaryPlural
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        fixed(
            "a {n, plural, other {x}} b\n\nc",
            "en-US",
            NoUnnecessaryPlural
        ),
        vec!["a x b\n\nc"]
    );
    assert_eq!(
        fixed(
            "{n, plural, other {a {n} items}}\n\nb",
            "en-US",
            NoRepeatedPluralNames
        ),
        vec!["{n, plural, other {a # items}}\n\nb"]
    );
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

const TEXT: &[&str] = &[
    "a",
    " ",
    "  ",
    "\n",
    "\n\n",
    "\t",
    "    ",
    "\n    ",
    "\r\n",
    "*",
    "**",
    "_",
    "~~",
    "`",
    "```",
    "[",
    "]",
    "(",
    ")",
    "](x)",
    "$[",
    "!",
    "!!",
    "!!{",
    "}!!",
    "\\",
    "\\{",
    "'",
    "'{'",
    "#",
    "# ",
    "\n# ",
    "1",
    "10",
    "one",
    ",",
    "&",
    "&amp",
    "<b>",
    "> ",
    "- ",
    "\n- ",
    "1. ",
    "x y",
    "é",
    "{",
    "}",
    "{a}",
    "{n}",
    "{n, number}",
    "::",
    "|",
    "-",
    "=",
    "=\n",
    "---\n",
    "<http://a.b>",
    "[a](b)",
    "`c`",
    "**b**",
    "1 item",
    "0 items",
];
const SELECTORS: &[&str] = &[
    "one", "zero", "two", "few", "many", "other", "=0", "=1", "=2", "=-1", "=01", "=10", "foo",
    "!", "`",
];
const KINDS: &[&str] = &["plural", "plural", "plural", "selectordinal", "select"];
const NAMES: &[&str] = &["n", "count", "-", "ツ"];
const SEPARATORS: &[&str] = &[", ", ",", " , ", ",\n"];

fn push_value(rng: &mut Rng, depth: usize, out: &mut String) {
    for _ in 0..rng.below(4) {
        match rng.below(10) {
            0..=5 => out.push_str(rng.pick(TEXT)),
            6 if depth < 3 => push_icu(rng, depth + 1, out),
            7 => out.push('#'),
            _ => out.push_str(rng.pick(&["x", " items", "\n"])),
        }
    }
}

fn push_icu(rng: &mut Rng, depth: usize, out: &mut String) {
    let (open, close) = [("{", "}"), ("{", "}"), ("!!{", "}!!")][rng.below(3)];
    out.push_str(open);
    out.push_str(rng.pick(&["", " ", "\n"]));
    out.push_str(rng.pick(NAMES));
    out.push_str(rng.pick(SEPARATORS));
    out.push_str(rng.pick(KINDS));
    out.push_str(rng.pick(SEPARATORS));
    // Arms that repeat a value make `NoUnnecessaryPlural` and `NoRepeatedPluralOptions` apply.
    let mut shared = String::new();
    push_value(rng, depth, &mut shared);
    for _ in 0..rng.below(4) {
        out.push_str(rng.pick(SELECTORS));
        out.push_str(rng.pick(&[" ", "", "\n"]));
        out.push('{');
        if rng.below(2) == 0 {
            out.push_str(&shared);
        } else {
            push_value(rng, depth, out);
        }
        out.push('}');
        out.push_str(rng.pick(&[" ", "", "\n"]));
    }
    if rng.below(5) != 0 {
        out.push_str("other {");
        out.push_str(&shared);
        out.push('}');
    }
    out.push_str(rng.pick(&["", " ", "\n"]));
    out.push_str(close);
}

fn message(rng: &mut Rng) -> String {
    let mut out = String::new();
    for _ in 0..1 + rng.below(4) {
        if rng.below(2) == 0 {
            push_icu(rng, 0, &mut out);
        } else {
            out.push_str(rng.pick(TEXT));
        }
    }
    out
}

#[test]
fn generated_fixes_parse() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut applied = HashMap::<DiagnosticName, usize>::new();
    for _ in 0..4000 {
        let content = message(&mut rng);
        let locale = ["en-US", "ru", "ja"][rng.below(3)];
        let diagnostics =
            validate_message_value(&harness::raw_message(&content), key_symbol(locale));
        let mut before = None;
        for diagnostic in diagnostics {
            if diagnostic.fixes.is_empty() || !PLURAL_RULES.contains(&diagnostic.name) {
                continue;
            }
            let before = *before.get_or_insert_with(|| unparsed_braces(&content));
            let after = unparsed_braces(&apply_fixes(&content, &diagnostic.fixes));
            assert!(
                before == 0 && after == 0,
                "{} fix for {content:?} ({locale}) leaves unparsed braces: {before} before, {after} after",
                diagnostic.name
            );
            *applied.entry(diagnostic.name).or_default() += 1;
        }
    }

    for rule in PLURAL_RULES {
        let count = applied.get(rule).copied().unwrap_or(0);
        assert!(count >= 20, "only {count} fixes from {rule} were checked");
    }
}
