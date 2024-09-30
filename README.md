# secret-redact

Rust crate for scrubbing obvious `KEY=value` secret patterns in configuration-like text while leaving comments intact.

## Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
secret-redact = "0.1"
```

```rust
use secret_redact::redact_text;

let cleaned = redact_text("OPENAI_API_KEY=sk-secret\n");
assert!(cleaned.contains("<redacted>"));
```

## Build and test

From this repository root:

```sh
cargo build
cargo test
```

CI runs `cargo test` on pushes and pull requests against `main`.
## Streaming

For iterators of log lines, `redact_lines` applies the same rules without manual buffering.
