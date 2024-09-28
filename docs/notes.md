# Operational notes

- Patterns deliberately skew conservative (`KEY=value` uppercase identifiers).
- Pair this crate with structured secret scanners (`gitleaks`, `trufflehog`)—redaction is a last-mile UX polish, not discovery.
- Streaming helpers rerun the matcher per line; prefer batching when the entire buffer is already available.
