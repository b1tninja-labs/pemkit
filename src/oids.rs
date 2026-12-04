//! The object identifiers this crate recognises, as DER contents octets (X.690 §8.19), and a dotted rendering.
//!
//! Each constant is checked against the arcs the RFC prints by `tests/oids.rs`, which encodes the arcs with
//! berkit and compares. Sources (all read through `rfc_read`, `docs/sources.md`): RFC 8017 Appendix C¶10
//! (`pkcs-1` = `iso(1) member-body(2) us(840) rsadsi(113549) pkcs(1) 1`, with its DER `2A 86 48 86 F7 0D 01 01`)
//! and A.1¶3 (`rsaEncryption OBJECT IDENTIFIER ::= { pkcs-1 1 }`); RFC 5480 §2.1.1¶2 (`id-ecPublicKey` =
//! `{ iso(1) member-body(2) us(840) ansi-X9-62(10045) keyType(2) 1 }`), §2.1.1.1 (the named curves), §2.1.2¶3
//! and ¶4 (`id-ecDH`, `id-ecMQV`).

use alloc::string::String;
use berkit::Mode;
use berkit::oid::ObjectIdentifier;
use core::fmt::Write as _;

/// `rsaEncryption`, 1.2.840.113549.1.1.1 (RFC 8017 A.1¶3 on `pkcs-1` of Appendix C¶10).
pub const RSA_ENCRYPTION: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01];
/// `id-ecPublicKey`, 1.2.840.10045.2.1 (RFC 5480 §2.1.1¶2).
pub const EC_PUBLIC_KEY: &[u8] = &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01];
/// `id-ecDH`, 1.3.132.1.12 (RFC 5480 §2.1.2¶3).
pub const EC_DH: &[u8] = &[0x2b, 0x81, 0x04, 0x01, 0x0c];
/// `id-ecMQV`, 1.3.132.1.13 (RFC 5480 §2.1.2¶4).
pub const EC_MQV: &[u8] = &[0x2b, 0x81, 0x04, 0x01, 0x0d];
/// `secp192r1`, 1.2.840.10045.3.1.1 (RFC 5480 §2.1.1.1¶5).
pub const SECP192R1: &[u8] = &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x01];
/// `secp224r1`, 1.3.132.0.33 (RFC 5480 §2.1.1.1¶8).
pub const SECP224R1: &[u8] = &[0x2b, 0x81, 0x04, 0x00, 0x21];
/// `secp256r1`, 1.2.840.10045.3.1.7 (RFC 5480 §2.1.1.1¶10).
pub const SECP256R1: &[u8] = &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07];
/// `secp384r1`, 1.3.132.0.34 (RFC 5480 §2.1.1.1¶13).
pub const SECP384R1: &[u8] = &[0x2b, 0x81, 0x04, 0x00, 0x22];
/// `secp521r1`, 1.3.132.0.35 (RFC 5480 §2.1.1.1¶16).
pub const SECP521R1: &[u8] = &[0x2b, 0x81, 0x04, 0x00, 0x23];

/// The named curves of RFC 5480 §2.1.1.1 that this crate names (the NIST prime curves).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NamedCurve {
    /// `secp192r1` (P-192).
    Secp192r1,
    /// `secp224r1` (P-224).
    Secp224r1,
    /// `secp256r1` (P-256).
    Secp256r1,
    /// `secp384r1` (P-384).
    Secp384r1,
    /// `secp521r1` (P-521).
    Secp521r1,
}

impl NamedCurve {
    /// The curve whose OID has exactly these contents octets, if it is one of the five.
    #[must_use]
    pub fn from_oid(contents: &[u8]) -> Option<Self> {
        Some(match contents {
            c if c == SECP192R1 => Self::Secp192r1,
            c if c == SECP224R1 => Self::Secp224r1,
            c if c == SECP256R1 => Self::Secp256r1,
            c if c == SECP384R1 => Self::Secp384r1,
            c if c == SECP521R1 => Self::Secp521r1,
            _ => return None,
        })
    }

    /// The OID contents octets of this curve.
    #[must_use]
    pub const fn oid(self) -> &'static [u8] {
        match self {
            Self::Secp192r1 => SECP192R1,
            Self::Secp224r1 => SECP224R1,
            Self::Secp256r1 => SECP256R1,
            Self::Secp384r1 => SECP384R1,
            Self::Secp521r1 => SECP521R1,
        }
    }
}

/// The dotted-decimal text of an OID given as contents octets, `None` if they are not a valid OBJECT IDENTIFIER
/// content. An arc beyond 128 bits is shown as `?`.
#[must_use]
pub fn dotted(contents: &[u8]) -> Option<String> {
    let oid = ObjectIdentifier::decode(contents, Mode::Der).ok()?;
    let mut s = String::new();
    for arc in oid.arcs() {
        if !s.is_empty() {
            s.push('.');
        }
        match arc.to_u128() {
            Some(v) => {
                let _ = write!(s, "{v}");
            }
            None => s.push('?'),
        }
    }
    Some(s)
}
