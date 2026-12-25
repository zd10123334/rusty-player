# Contributing

Contributions are welcome. Please keep changes focused and include tests or a
clear verification step for behavior changes.

## Before submitting

1. Install Rust stable and the platform audio/GUI libraries listed in
   [`.github/workflows/release-linux.yml`](.github/workflows/release-linux.yml).
2. Run `cargo fmt --check`.
3. Run `cargo test`.
4. Use `cargo clippy --all-targets -- -D warnings` when the change affects Rust
   code.

## Reporting issues

Use the bug report template for crashes or playback problems. Include the Rusty
Player version, operating system, media format or codec, reproduction steps,
and relevant terminal output.

For feature requests, explain the problem, the proposed behavior, and a
realistic example of how the feature would be used.
