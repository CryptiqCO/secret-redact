use secret_redact::redact_lines;

#[test]
fn streaming_redaction_preserves_comments() {
    let lines = vec!["AWS_SECRET_ACCESS_KEY=abcd1234", "# comment stays"];
    let out = redact_lines(lines.into_iter());
    assert!(out[0].contains("<redacted>"));
    assert_eq!(out[1], "# comment stays");
}
