//! Redaction helpers for config-like snippets.

use regex::Regex;
use std::sync::OnceLock;

fn pair_pattern() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?mi)^(?!#)(?P<key>[A-Z0-9_\.]{3,})\s*=\s*(?P<val>\S+)")
            .expect("regex is valid")
    })
}

/// Replace suspicious `KEY=value` assignments while preserving comments.
pub fn redact_text(input: &str) -> String {
    pair_pattern()
        .replace_all(input, "${key}=<redacted>")
        .to_string()
}

/// Convenience helper for line iterators (streaming logs).
pub fn redact_lines<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<String> {
    lines.map(redact_text).collect()
}
