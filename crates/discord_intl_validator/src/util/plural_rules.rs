use super::plural_option_data::{CARDINAL_PLURAL_SELECTORS, ORDINAL_PLURAL_SELECTORS};
use std::collections::{HashMap, HashSet};

pub fn is_valid_cardinal_selector(selector: &str, locale: &str) -> bool {
    get_valid_cardinal_selectors(locale).map_or(false, |options| options.contains(selector))
}

#[allow(unused)]
pub fn is_valid_ordinal_selector(selector: &str, locale: &str) -> bool {
    get_valid_cardinal_selectors(locale).map_or(false, |options| options.contains(selector))
}

/// The cardinal plural categories of `locale`, such as `one` and `other` for `en`, or `None` when
/// no plural rules are known for it.
///
/// `locale` is a BCP-47 tag, resolved as described in [plural_rules_locales].
pub fn get_valid_cardinal_selectors(locale: &str) -> Option<HashSet<&'static str>> {
    find_rules(&CARDINAL_PLURAL_SELECTORS, locale)
}

/// The ordinal plural categories of `locale`, such as `one`, `two`, `few` and `other` for `en`,
/// or `None` when no ordinal rules are known for it.
///
/// `locale` is a BCP-47 tag, resolved as described in [plural_rules_locales].
pub fn get_valid_ordinal_selectors(locale: &str) -> Option<HashSet<&'static str>> {
    find_rules(&ORDINAL_PLURAL_SELECTORS, locale)
}

fn find_rules(
    rules: &HashMap<&'static str, HashSet<&'static str>>,
    locale: &str,
) -> Option<HashSet<&'static str>> {
    plural_rules_locales(locale)
        .iter()
        .find_map(|name| rules.get(name.as_str()))
        .cloned()
}

/// The plural rule locales to try for a BCP-47 `locale`, most specific first.
///
/// Subtags may be separated by `-` or `_` and are matched without regard to case. Variants,
/// extensions and private use subtags (everything from the first single-character subtag) are
/// ignored. The language with its script and region is tried first, then with only its region,
/// then with only its script, then the language alone. So `pt-PT` uses the cardinal rules of
/// `pt_PT` and, since there are no ordinal rules for `pt_PT`, the ordinal rules of `pt`, while
/// `fr-CA` and `zh-Hant-TW` use the rules of `fr` and `zh`.
///
/// A tag that does not start with a language subtag, such as `x-private` or an empty string, has
/// no candidates. Like a language without rules, it is treated as having no known plural rules.
pub fn plural_rules_locales(locale: &str) -> Vec<String> {
    let mut subtags = locale.split(['-', '_']);
    let language = subtags.next().unwrap_or_default();
    if !(2..=8).contains(&language.len()) || !language.bytes().all(|b| b.is_ascii_alphabetic()) {
        return vec![];
    }
    let language = language.to_ascii_lowercase();
    let mut script = None;
    let mut region = None;
    for subtag in subtags.take_while(|subtag| subtag.len() > 1) {
        let alphabetic = subtag.bytes().all(|b| b.is_ascii_alphabetic());
        let numeric = subtag.bytes().all(|b| b.is_ascii_digit());
        match subtag.len() {
            4 if alphabetic && script.is_none() && region.is_none() => {
                let (first, rest) = subtag.split_at(1);
                script = Some(first.to_ascii_uppercase() + &rest.to_ascii_lowercase());
            }
            2 if alphabetic && region.is_none() => region = Some(subtag.to_ascii_uppercase()),
            3 if numeric && region.is_none() => region = Some(subtag.to_owned()),
            _ => {}
        }
    }
    let mut candidates = vec![];
    if let (Some(script), Some(region)) = (&script, &region) {
        candidates.push(format!("{language}_{script}_{region}"));
    }
    if let Some(region) = &region {
        candidates.push(format!("{language}_{region}"));
    }
    if let Some(script) = &script {
        candidates.push(format!("{language}_{script}"));
    }
    candidates.push(language);
    candidates
}
