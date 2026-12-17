/// Whether `value` is a signed decimal integer written the one way that it formats, without a
/// plus sign or leading zeros.
pub(crate) fn canonical_integer(value: &str) -> bool {
    let digits = value.strip_prefix('-').unwrap_or(value);
    !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && (digits == "0" && value == "0" || !digits.starts_with('0'))
}

/// Whether `selector` is an exact selector such as `=1` whose value is a canonical integer.
pub(crate) fn is_canonical_exact_selector(selector: &str) -> bool {
    selector.strip_prefix('=').is_some_and(canonical_integer)
}
