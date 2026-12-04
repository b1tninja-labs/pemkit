//! The SubjectPublicKeyInfo container: not built (ROADMAP M5).

// Test code: narrowing casts on small test values and format arguments kept readable.
#![allow(clippy::pedantic)]

#[test]
#[ignore = "not implemented: RFC 5280 section 4.1.2.7 unread; tlskit-der keeps its own parser until then"]
fn a_subject_public_key_info_parses_and_writes() {
    todo!("PUBLIC KEY block into algorithm, parameters and key bits");
}
