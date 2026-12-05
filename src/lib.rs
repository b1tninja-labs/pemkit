//! PEM (RFC 7468) and private-key container reading and writing, first-party, `no_std` plus `alloc`, `unsafe`
//! forbidden, no I/O and no third-party dependency. The one dependency is the sibling crate `berkit` (ASN.1 BER
//! and DER), by path.
//!
//! `pemkit` returns **neutral typed structs** ([`key::RsaPrivate`], [`key::EcPrivate`], [`key::CurvePrivate`] for
//! the RFC 8410 Edwards and Montgomery keys, [`key::OtherPrivate`]) of
//! big-endian octets. It does no cryptography and does not depend on any crypto crate: turning a key into a
//! signing object, checking `p * q = n` or a scalar's range, and decrypting an encrypted key are the caller's.
//!
//! | Module | What |
//! |---|---|
//! | [`base64`], [`pem`], [`label`] | strict base64 and RFC 7468 text, many blocks per text, decode and encode, labels |
//! | [`key`] | PKCS #8, PKCS #1 and SEC1 private keys into neutral structs; strict DER by default, BER on request |
//! | [`mod@write`] | the same containers back to DER and PEM |
//! | [`spki`] | the stand-alone `SubjectPublicKeyInfo` (`PUBLIC KEY`) and bare `RSAPublicKey` as neutral pieces, parsed and written; typed key interpretation is `x509kit`'s |
//! | [`oids`] | the object identifiers used, as DER contents, with the RFC arcs they were checked against |
//! | [`zeroize`] | best-effort wiping and the [`zeroize::Secret`] buffer |
//! | [`der`] | the berkit types in this crate's signatures ([`DerError`], `ErrorClass`, `Mode`), re-exported so a consumer needs no direct berkit dependency |
//! | [`error`] | typed errors that never carry input octets |
//!
//! Encrypted private keys are refused ([`KeyError::Encrypted`]); see `ROADMAP.md` for the open decryption row.
//!
//! ```
//! let text = pemkit::pem::encode("CERTIFICATE", &[0x30, 0x00]).unwrap();
//! let block = pemkit::pem::parse_one(&text).unwrap();
//! assert_eq!(block.label, "CERTIFICATE");
//! assert_eq!(block.data, [0x30, 0x00]);
//! ```

#![no_std]

extern crate alloc;

pub mod base64;
pub mod der;
pub mod error;
pub mod key;
pub mod label;
pub mod oids;
pub mod pem;
pub mod spki;
pub mod write;
pub mod zeroize;

pub use der::Error as DerError;
pub use error::{KeyError, PemError};
pub use key::{CurvePrivate, EcPrivate, Encoding, OtherPrivate, PrivateKey, RsaPrivate};
pub use label::Label;

/// The name of this crate, as Cargo knows it.
#[must_use]
pub const fn name() -> &'static str {
    env!("CARGO_PKG_NAME")
}
