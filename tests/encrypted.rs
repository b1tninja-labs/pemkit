//! Decryption of encrypted private keys: not built (ROADMAP M5).

// Test code: narrowing casts on small test values and format arguments kept readable.
#![allow(clippy::pedantic)]

#[test]
#[ignore = "not implemented: needs PBKDF2, HMAC and AES-CBC; owner decision D1 in ROADMAP.md"]
fn pbes2_decrypts_an_encrypted_pkcs8_key() {
    todo!("RFC 8018 section 6.2 PBES2 over the RFC 5958 EncryptedPrivateKeyInfo");
}

#[test]
#[ignore = "not implemented: legacy Proc-Type PEM, RFC 1421 unread, blocked like PBES2"]
fn a_legacy_proc_type_pem_block_is_decrypted() {
    todo!("traditional encrypted PEM with DEK-Info");
}
