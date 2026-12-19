use crate::harness;
use discord_intl_validator::validators::{NoInvalidPluralSelector, NoUnknownOrdinalLocale};
use discord_intl_validator::{
    get_valid_cardinal_selectors, get_valid_ordinal_selectors, plural_rules_locales,
    validate_translation_value, DiagnosticName,
};

fn names(locale: &str, content: &str) -> Vec<DiagnosticName> {
    validate_translation_value(&harness::raw_message(content), locale)
        .into_iter()
        .map(|diagnostic| diagnostic.name)
        .collect()
}

#[test]
fn candidates_go_from_most_to_least_specific() {
    assert_eq!(plural_rules_locales("fr"), ["fr"]);
    assert_eq!(plural_rules_locales("fr-CA"), ["fr_CA", "fr"]);
    assert_eq!(plural_rules_locales("es-419"), ["es_419", "es"]);
    assert_eq!(
        plural_rules_locales("zh-Hant-TW"),
        ["zh_Hant_TW", "zh_TW", "zh_Hant", "zh"]
    );
    assert_eq!(plural_rules_locales("kok-Latn"), ["kok_Latn", "kok"]);
}

#[test]
fn separators_and_case_do_not_matter() {
    for locale in ["pt-PT", "pt_PT", "PT-pt", "pt-pt"] {
        assert_eq!(plural_rules_locales(locale), ["pt_PT", "pt"], "{locale}");
    }
    assert_eq!(plural_rules_locales("ZH-hant"), ["zh_Hant", "zh"]);
}

#[test]
fn variants_extensions_and_private_use_are_ignored() {
    assert_eq!(plural_rules_locales("de-DE-u-co-phonebk"), ["de_DE", "de"]);
    assert_eq!(plural_rules_locales("de-1996"), ["de"]);
    assert_eq!(plural_rules_locales("en-x-US"), ["en"]);
}

#[test]
fn tags_without_a_language_have_no_candidates() {
    for locale in ["", "-", "x-private", "i-klingon", "e", "123", "en😀"] {
        assert_eq!(
            plural_rules_locales(locale),
            Vec::<String>::new(),
            "{locale}"
        );
    }
}

#[test]
fn region_variants_use_the_rules_of_their_language() {
    for (locale, language) in [
        ("en-US", "en"),
        ("en_GB", "en"),
        ("es-419", "es"),
        ("fr-CA", "fr"),
        ("sv-SE", "sv"),
        ("zh-Hant-TW", "zh"),
        ("ZH-cn", "zh"),
    ] {
        assert!(
            get_valid_cardinal_selectors(language).is_some(),
            "{language}"
        );
        assert_eq!(
            get_valid_cardinal_selectors(locale),
            get_valid_cardinal_selectors(language),
            "{locale}"
        );
        assert_eq!(
            get_valid_ordinal_selectors(locale),
            get_valid_ordinal_selectors(language),
            "{locale}"
        );
    }
}

#[test]
fn rules_specific_to_a_script_or_region_are_preferred() {
    assert_eq!(
        get_valid_cardinal_selectors("pt-PT"),
        get_valid_cardinal_selectors("pt_PT")
    );
    assert_eq!(
        get_valid_ordinal_selectors("kok-Latn-IN"),
        get_valid_ordinal_selectors("kok_Latn")
    );
}

#[test]
fn portugal_falls_back_to_portuguese_ordinals() {
    assert_eq!(
        get_valid_ordinal_selectors("pt-PT"),
        get_valid_ordinal_selectors("pt")
    );
    for locale in ["pt-PT", "pt_PT"] {
        assert_eq!(
            names(locale, "{n, selectordinal, other {#º}}"),
            vec![],
            "{locale}"
        );
        assert_eq!(
            names(locale, "{n, selectordinal, one {#º} other {#º}}"),
            vec![DiagnosticName::NoInvalidOrdinalSelector],
            "{locale}"
        );
    }
}

#[test]
fn unknown_locales_have_no_rules() {
    for locale in ["", "xx", "xx-YY", "x-private", "tlh-Latn"] {
        assert_eq!(get_valid_cardinal_selectors(locale), None, "{locale}");
        assert_eq!(get_valid_ordinal_selectors(locale), None, "{locale}");
        assert_eq!(
            names(locale, "{n, selectordinal, other {#}}"),
            vec![DiagnosticName::NoUnknownOrdinalLocale],
            "{locale}"
        );
    }
}

#[test]
fn rules_accept_tags_in_either_form() {
    let message = harness::raw_message("{n, plural, one {#} few {#} other {#}}");
    for locale in ["fr-CA", "fr_CA", "FR"] {
        let invalid = harness::summarize(
            &harness::validate_with(&message, NoInvalidPluralSelector::new(locale.into()))
                .unwrap_or_default(),
        );
        assert_eq!(
            invalid.iter().map(|(name, _, _)| *name).collect::<Vec<_>>(),
            vec![DiagnosticName::NoInvalidPluralSelector],
            "{locale}"
        );
    }
    let ordinal = harness::raw_message("{n, selectordinal, one {#} other {#}}");
    for locale in ["en_US", "EN-gb"] {
        assert_eq!(
            harness::validate_with(&ordinal, NoUnknownOrdinalLocale::new(locale.into()))
                .unwrap_or_default()
                .len(),
            0,
            "{locale}"
        );
    }
}
