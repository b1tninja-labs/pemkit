# pemkit sources: the specification spine

Started 2026-12-04. Every entry came through the `primarysource` tools (`rfc_info`, `rfc_outline`, `rfc_read`, `rfc_grep`,
`rfc_errata`, `rfc_search`). States:

- **Read**: the text was read with `rfc_read`; the `cite:` style label is given (`RFC <n> §<section> "<title>"`).
  `rfc_cite` was not called, so no span hash is recorded.
- **Status**: `rfc_info` confirmed title, status and the obsoletes graph, nothing more.
- **Unread / unverified**: the number appears inside a document that was read, or is an intended source only; the text was
  not read, so no claim in this repository rests on it.

Nothing here quotes a specification at length. Status was confirmed with `rfc_info` before any RFC was relied on.
`tests/docs_sync.rs` fails when an RFC named in the matrix has no entry here.

## PEM and base64

| Document | Used for | State |
|---|---|---|
| RFC 7468, Textual Encodings of PKIX, PKCS, and CMS Structures (2015-04, PROPOSED STANDARD, **current**) | The PEM grammar, the label rules, the tolerances, every example figure used as a test vector | **Read:** §2 (cite: `RFC 7468 §2 "General Considerations"`), §3 (`RFC 7468 §3 "ABNF"`, Figures 1 to 3), §4 (`RFC 7468 §4 "Guide"`, Figure 4 and the module OIDs), §5.1 and §5.2 (Figures 6 and 7), §5.3, §6, §7, §8, §9 (Figures 8 to 11, by `rfc_read` of lines 406 to 656), §10 to §14 (Figures 12 to 15, security considerations), Appendix A (Figures 16 to 19) and Appendix B (lines 919 to 1061). **Errata read:** 4508 (verified, technical, §3: BEGIN and END are case-sensitive). Not read: §1, §15, the acknowledgements |
| RFC 4648, The Base16, Base32, and Base64 Data Encodings (2006-10, PROPOSED STANDARD, current) | The alphabet, padding, canonical encoding, test vectors | **Read:** §3.5 (`RFC 4648 §3.5 "Canonical Encoding"`; erratum on this section exists and was not read), §4 (`RFC 4648 §4 "Base 64 Encoding"`, Table 1), §10 (`RFC 4648 §10 "Test Vectors"`, the base64 lines). Not read: §3.1 to §3.4, §5 and later, the errata of §3.5 and §10 |
| RFC 1421, Privacy Enhancement for Internet Electronic Mail Part I (1993-02, **HISTORIC**) | The legacy encapsulated headers (`Proc-Type`, `DEK-Info`) that RFC 7468 excludes | **Status only.** Named by RFC 7468 §2¶5 and RFC 5915 §4¶6. Unread |

## Private key containers

| Document | Used for | State |
|---|---|---|
| RFC 5958, Asymmetric Key Packages (2010-08, PROPOSED STANDARD, **current**, obsoletes RFC 5208) | `OneAsymmetricKey` / `PrivateKeyInfo`, `EncryptedPrivateKeyInfo`, BER and DER, the PEM labels | **Read:** §2 (`RFC 5958 §2 "Asymmetric Key Package CMS Content Type"`), §3 (`RFC 5958 §3 "Encrypted Private Key Info"`), §5 (`RFC 5958 §5 "Other Private-Key Format Considerations"`), Appendix A (lines 577 to 747: the module is `DEFINITIONS IMPLICIT TAGS`, so `attributes [0]` is constructed and `publicKey [1]` primitive). **Errata read:** 2653 (technical, the CONTENT-TYPE exhibit) and 8490 (editorial, a missing `]]`); neither changes a field read here. Not read: §1, §4, §6, §7 |
| RFC 5208, PKCS #8 v1.2 (2008-05, informational, **OBSOLETE**, obsoleted by RFC 5958) | none | **Status only.** Never cite; RFC 5958 §2¶7 says version 1 PrivateKeyInfo is the same as in it |
| RFC 8017, PKCS #1 v2.2 (2016-11, INFORMATIONAL, current) | `RSAPrivateKey`, `rsaEncryption`, the `pkcs-1` OID | **Read:** A.1, A.1.1, A.1.2 (`RFC 8017 §A.1 "RSA Key Representation"`, lines 3030 to 3198), Appendix C ¶2 to ¶10 (the `pkcs-1` OID and its DER `2A 86 48 86 F7 0D 01 01`, lines 3835 to 3875), `rfc_grep` for `BEGIN`, `PRIVATE KEY` and `.pem` (no hit names a PEM label). **Errata:** the five verified are on A.2.3, A.2.4, 8.1.1, B.1, 11.2 and 7.2, none on A.1. Not read: the rest |
| RFC 5915, Elliptic Curve Private Key Structure (2010-06, INFORMATIONAL, current) | `ECPrivateKey`, the `EC PRIVATE KEY` label | **Read:** §1, §2 (lines 1 to 96), §3 (`RFC 5915 §3 "Elliptic Curve Private Key Format"`), §4 (`RFC 5915 §4 "Other Considerations"`). **Errata read:** 2698 (verified, §4: `DEK-Info`, separate lines and a blank line) and 3962 (verified, §3: `ECParameters` is not parameterised). Not read: §5 |
| RFC 5480, Elliptic Curve Cryptography Subject Public Key Information (2009-03, PROPOSED STANDARD, current, updated by RFC 8813) | `id-ecPublicKey`, `ECParameters`, the named curve OIDs, `ECPoint` | **Read:** §2.1, §2.1.1, §2.1.1.1, §2.1.2, §2.2 (`RFC 5480 §2.2 "Subject Public Key"`, lines 161 to 381). Errata (two verified) not read. Not read: RFC 8813, §3 onwards |
| RFC 8018, PKCS #5 v2.1 (2017-01, INFORMATIONAL, current, updated by RFC 9579 and RFC 9879) | The open decryption row (PBES2) | **Read:** §6.2 (`RFC 8018 §6.2 "PBES2"`, 6.2.1 and 6.2.2). **Outline only:** Appendix A.4 (PBES2 ASN.1), B.2. The four verified errata and the two updating RFCs are not read |
| RFC 8410, Algorithm Identifiers for Ed25519, Ed448, X25519, and X448 (2018-08, PROPOSED STANDARD, current, updated by RFC 9295) | The open row for the curve25519 keys | **Status only.** Unread |
| RFC 5280, Internet X.509 PKI Certificate and CRL Profile | The open `SubjectPublicKeyInfo` row (§4.1.2.7) and the `AlgorithmIdentifier` named by RFC 7468 §2¶4 | **Unread**; named by RFC 7468 §13¶1 and §2¶4. No claim rests on it |

## Test-infrastructure only

| Document | Used for | State |
|---|---|---|
| RFC 3174, US Secure Hash Algorithm 1 (SHA1) | The std-only SHA-1 in `tests/roadmap_rows.rs`, copied from `certpath`, whose `docs/sources.md` records the read of §4, §5, §6 and §7.3 | **Not re-read here.** The code is checked by the RFC's own §7.3 vectors in `roadmap_rows::sha1_matches_the_rfc_3174_vectors` |
| ITU-T X.690 (BER and DER) | Everything the container reader does is berkit's; this crate states no X.690 rule of its own | **Not read here.** berkit's own notes record its reading |

## Not RFCs

| Source | Used for | State |
|---|---|---|
| Git for Windows `openssl.exe` 3.5.6 | Oracle only: generated the fixtures under `tests/data` and printed the expected numbers | `docs/notes/oracles.md`. Not a specification |
| The `RSA PRIVATE KEY` PEM label | `Label::RsaPrivateKey` | **Unverified.** OpenSSL convention; no RFC read names it |
| The NIST curve order sizes (FIPS 186) | Would give the expected scalar length per curve | **Not consulted.** `parse_ec_sec1` does not check the scalar length against the curve; RFC 5915 §3¶4 gives only the formula |
