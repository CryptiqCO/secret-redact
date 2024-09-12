use secret_redact::redact_text;

#[test]
fn scrubs_uppercase_secret_pairs() {
    let raw = "OPENAI_API_KEY=sk-not-real\nPUBLIC_URL=https://example.com\n";
    let out = redact_text(raw);
    assert!(!out.contains("sk-not-real"));
    assert!(out.contains("OPENAI_API_KEY=<redacted>"));
    assert!(out.contains("https://example.com"));
}

#[test]
fn leaves_hashes_alone() {
    let raw = "# OPENAI_API_KEY=still-visible\n";
    assert_eq!(redact_text(raw), raw);
}
