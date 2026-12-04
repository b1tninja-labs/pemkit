# Oracles

Git for Windows' `C:\Program Files\Git\usr\bin\openssl.exe`, OpenSSL 3.5.6 (7 Apr 2026). An oracle for fixtures only: **no
test runs OpenSSL.** Generated once (2026-12-04) into a scratch directory outside the repository and copied to `tests/data`:

| File | Command (all `-noout` printing aside) |
|---|---|
| `rsa512.pk8.pem` | `openssl genrsa 512`, which writes PKCS 8 in 3.x |
| `rsa512.pk1.pem` | `openssl rsa -in rsa512.pk8.pem -traditional` |
| `p256.sec1.pem`, `p384.sec1.pem`, `p521.sec1.pem` | `openssl ecparam -name prime256v1 / secp384r1 / secp521r1 -genkey -noout` |
| `p256.pk8.pem`, `p384.pk8.pem`, `p521.pk8.pem` | `openssl pkcs8 -topk8 -nocrypt` of the SEC1 files |
| `p256.enc.pem` | `openssl pkcs8 -topk8 -v2 aes-128-cbc -passout pass:pemkit` |
| `p256.legacyenc.pem` | `openssl ec -aes128 -passout pass:pemkit` (traditional encrypted, `Proc-Type` header) |

The keys are throwaway, 512-bit RSA and fresh EC keys, never used for anything. The expected numbers in
`tests/support/mod.rs` (`RSA_N`, `RSA_D`, `RSA_P`, `RSA_Q`, `RSA_DP`, `RSA_DQ`, `RSA_QINV`, `P256_PRIV`, `P256_PUB` and the
384 and 521 ones) were produced from `openssl rsa -text -noout` and `openssl ec -text -noout` by a shell script with the
leading `00` sign octets of the printout removed, except `P521_PRIV`, whose leading `00` is part of the 66-octet scalar
as encoded (the test checks length 66). OpenSSL's `asn1parse` showed the PKCS 8 shape (version 0, `id-ecPublicKey`, the
curve OID, an OCTET STRING holding an `ECPrivateKey` without `[0]` and with `[1]`).

Also an oracle, with a caveat: the writers are compared **byte for byte** against OpenSSL's DER. That shows `pemkit` agrees
with OpenSSL, which is evidence for the PKCS 8 EC parameters choice (`docs/notes/encodings.md`), not for the RFC.

RFC examples are not oracles but specification text: `tests/support/mod.rs` holds Figures 6 to 19 of RFC 7468 as
`rfc_read` returned them; the three figures the RFC prints twice with another label have identical bodies in the copy
(checked once with a script, and by `pem::rfc7468_figures_decode_and_re_encode_byte_for_byte`).
