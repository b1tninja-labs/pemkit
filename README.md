# pemkit

First-party Rust PEM (RFC 7468) and private-key container reading and writing (PKCS#8, PKCS#1, SEC1), no I/O and no third-party dependency, built on berkit.

Status: scaffold. Nothing here is implemented beyond `name()`.

## Use

    cargo add pemkit    # after the first publish; the name is not yet reserved
    cargo run

## Develop

    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test
    cargo doc --no-deps

Minimum supported Rust version: 1.85 (see `docs/msrv.md`). Contributing: `CONTRIBUTING.md`.
