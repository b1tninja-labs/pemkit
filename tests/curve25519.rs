//! Ed25519, Ed448, X25519 and X448 private keys: not built (ROADMAP M5).

// Test code: narrowing casts on small test values and format arguments kept readable.
#![allow(clippy::pedantic)]

#[test]
#[ignore = "not implemented: RFC 8410 text unread"]
fn edwards_and_montgomery_keys_load_and_write() {
    todo!("PKCS 8 keys of the four algorithms");
}
