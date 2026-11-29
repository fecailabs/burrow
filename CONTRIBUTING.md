# Contributing

Contributions are welcome. Please open an issue to discuss significant changes before
sending a pull request.

## Development

```bash
cargo build --release
cargo test --all
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

`cargo fmt --all -- --check` must print nothing and `cargo clippy` must pass with no
warnings before a pull request.

## Structure

- `src/cli.rs` parses the command line.
- `src/engine.rs` orchestrates discovery, concurrency and recursion.
- `src/request.rs` builds and sends requests and holds the rate limiter.
- `src/rules.rs` parses and applies matchers and filters.
- `src/calibrate.rs` fingerprints wildcard responses.
- `src/wordlist.rs` loads wordlists and expands extensions.
- `src/output.rs` renders plain and JSON output.

The built-in wordlist lives in `src/wordlist.txt` and is embedded at compile time.

## Scope

burrow is for authorised security testing and research. Fuzz only hosts you own or are
permitted to assess.
