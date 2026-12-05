# pemkit roadmap: the obligation matrix and the open decisions

Written 2026-12-04. `pemkit` is a first-party `no_std` plus `alloc` Rust crate that reads and writes PEM (RFC 7468) and the
private-key containers PKCS #8, PKCS #1 and SEC1, returning neutral typed structs. `PLAN.md` holds the scope; rows are
`Status | Obligation | Anchor | Test`, the grammar `projecthub sync` reads for Rust projects, as in `certpath` and `tlskit`.
`tests/roadmap_rows.rs` enforces that every row names a test that exists.

Status:

- `[ok]` the named tests exist and pass.
- `[open]` not built; the named test is an `#[ignore = "not implemented: ..."]` stub under `tests/`. Fill the stub in when
  the row is built; never delete it.

Status as of this revision: **built and tested for PEM, the three key containers, their writers and the hostile-input
and no-leak suites** (M0 to M4), and, since the M7 milestone, the RFC 8410 Edwards and Montgomery private keys and the
stand-alone `SubjectPublicKeyInfo` container with its bare `RSAPublicKey` (neutral pieces only: typed interpretation of a
public key is `x509kit`'s, `docs/notes/spki.md`). Two rows stay open stubs (M5), both for the same reason: decryption of
an encrypted key and of the legacy encrypted PEM need cryptographic primitives that this crate must not contain
(`docs/notes/decryption.md` lists exactly which).

## Row identity

`projecthub` derives a row's id from its Obligation cell: the words are the lower-cased runs of `[a-z0-9]`; the id is the
first six words (cut at 40 characters) followed by six hex digits of the SHA-1 of the first 80 characters of the words
joined by single spaces. `tests/roadmap_rows.rs` computes the same id with a std-only SHA-1 of its own and requires it to
be unique. The start of an Obligation is therefore its name: do not reword the first 80 normalised characters of a row
that has an issue; edit after them. When a row is partly built, leave the open row's start alone and put the finished
slice in a new `[ok]` row. A cell must not contain an unescaped pipe (write `\|`), and an `[ok]` row must name a test.
`docs/notes/roadmap-rows.md` records what `projecthub` reads and what it does not. This crate's rows were not run
through `projecthub`.

## Obligations

Each row is one obligation with its anchor (a specification section) and its test; its dependencies are written at the end
of the Obligation cell as `Depends on:` followed by test names. A milestone is a group of rows that can close together;
dependencies may point to an earlier milestone, never a later one (`tests/roadmap_rows.rs` checks this).

Anchor convention: "(read)" after a section means its text was read through `primarysource` on 2026-12-04 and
`docs/sources.md` gives the `cite:` label; "(status only)" means `rfc_info` was the only call; "(unread)" means the number
appears in a document that was read but its own text was not. Nothing in the matrix is from memory.

### M0 Spine

The matrix, its check, the build constraints and the documentation sync. Nothing here touches a PEM or a key.

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [ok] | The matrix check: every row of this table names a test that exists, open rows start with an ignored stub, row ids derived by the projecthub rule (computed with a std-only SHA-1 inside the test) are unique, a test is named by one row, every Depends on entry names a test of the same or an earlier milestone, and every backticked path in an Anchor cell exists. Depends on: nothing. | RFC 3174 §4, §5, §6.1, §7.3 (copied from `certpath`, which read them; not re-read here); `docs/notes/roadmap-rows.md` | `roadmap_rows::roadmap_rows_match_the_test_suite`; `roadmap_rows::derived_id_matches_the_projecthub_rule`; `roadmap_rows::sha1_matches_the_rfc_3174_vectors`; `roadmap_rows::dependency_check_rejects_a_forward_edge`; `roadmap_rows::table_shape_problems_are_reported`; `roadmap_rows::names_a_test_follows_projecthub`; `roadmap_rows::every_row_parses` |
| [ok] | The crate is no_std plus alloc with no std path in src, unsafe is forbidden and absent, nothing in src names tlskit, and the MSRV (1.85) is the same in Cargo.toml, clippy.toml, docs/msrv.md and the CI workflow. Depends on: nothing. | `docs/msrv.md`; `docs/layout.md`; `.github/workflows/ci.yml`; `Cargo.toml` | `nostd::library_source_names_no_std_path`; `nostd::msrv_is_declared_consistently`; `nostd::nothing_in_src_names_tlskit`; `nostd::unsafe_is_forbidden_by_the_lint_table_and_absent_from_src` |
| [ok] | The only dependency is the first-party sibling berkit by the relative path ../berkit/crates/berkit, no third-party dependency of any kind, and every CI job checks berkit out beside pemkit. Depends on: nothing. | `docs/notes/dependencies.md`; `AGENTS.md`; `.github/workflows/ci.yml` | `nostd::manifest_has_no_third_party_dependency`; `nostd::sibling_berkit_is_declared_by_relative_path_and_checked_out_in_ci` |
| [ok] | Every RFC named in an Anchor cell of this matrix has an entry in docs/sources.md, and every docs/notes file is listed in docs/layout.md. Depends on: nothing. | `docs/sources.md`; `docs/layout.md` | `docs_sync::every_rfc_in_the_matrix_is_in_sources`; `docs_sync::every_note_is_listed_in_layout` |

### M1 Base64, PEM and labels

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [ok] | Base64 uses the RFC 4648 section 4 alphabet exactly (Table 1), encodes with padding and no line breaks, reproduces the section 10 test vectors, and round-trips every length. Depends on: nothing. | RFC 4648 §4, §10 (read) | `base64::rfc4648_section_10_base64_vectors`; `base64::the_alphabet_is_table_1_of_rfc_4648`; `base64::every_length_round_trips` |
| [ok] | The base64 decoder is strict: it refuses characters outside the alphabet, a length that is not a multiple of four, padding anywhere but the end or of the wrong size, and nonzero pad bits (policy: RFC 4648 section 3.5 lets a decoder choose), so each octet string has one encoding. Depends on: base64::rfc4648_section_10_base64_vectors. | RFC 4648 §3.5 (read); RFC 7468 §14 ¶2 (read) | `base64::base64_is_strict` |
| [ok] | Every labelled example figure of RFC 7468 (Figures 6 and 8 to 19) decodes under its label and re-encodes byte for byte, and the figures the RFC prints twice with another label carry the same octets. Depends on: base64::base64_is_strict. | RFC 7468 §3 Figure 3, §5 to §13, Appendix A (read) | `pem::rfc7468_figures_decode_and_re_encode_byte_for_byte` |
| [ok] | The parser ignores explanatory text before the first boundary (RFC 7468 Figure 7), accepts CRLF, CR and LF line ends, blanks at line ends and a missing final newline, and accepts other line widths made of whole four-character groups. Depends on: pem::rfc7468_figures_decode_and_re_encode_byte_for_byte. | RFC 7468 §2 ¶1, ¶6, ¶7, ¶8, §5.2 (read) | `pem::figure_7_explanatory_text_before_the_boundary_is_ignored`; `pem::line_ends_blanks_and_a_missing_final_newline_are_tolerated`; `pem::other_line_widths_are_accepted_in_whole_groups` |
| [ok] | The parser refuses a malformed BEGIN line, a label outside the section 3 production, a missing or mismatched END line, header lines such as Proc-Type, blank lines or inner whitespace in the base64, an empty body and lower-case boundaries, and accepts the empty label the grammar allows. Depends on: pem::rfc7468_figures_decode_and_re_encode_byte_for_byte. | RFC 7468 §2 ¶2, ¶3, ¶5, §3 ¶8, ¶9, erratum 4508 (read) | `pem::malformed_boundaries_labels_and_bodies_are_refused`; `pem::an_empty_label_is_allowed_by_the_grammar` |
| [ok] | A text may hold many blocks: the strict mode allows text before the first block and only blank lines after, the lenient mode ignores text outside the boundaries, a bundle keeps its order, and parse_one refuses a second block. Depends on: pem::rfc7468_figures_decode_and_re_encode_byte_for_byte. | RFC 7468 §2 ¶9, §5.2 (read) | `pem::strict_allows_text_only_before_the_first_block`; `pem::lenient_ignores_text_between_and_after_blocks`; `pem::a_bundle_keeps_order_and_labels` |
| [ok] | The encoder writes Figure 3: 64 characters per line, LF line ends, a final newline, and refuses an invalid label; decoded octets are wiped on drop and a block shows only its label and length in Debug. Depends on: pem::rfc7468_figures_decode_and_re_encode_byte_for_byte. | RFC 7468 §2 ¶8, §3 Figure 3 (read) | `pem::encode_wraps_at_64_and_round_trips_every_length`; `pem::a_block_shows_no_octets_in_debug` |
| [ok] | Input is bounded: 16 MiB of text, 4096 blocks and 1024 characters per base64 line (policies) fail with a typed error before any large allocation. Depends on: pem::rfc7468_figures_decode_and_re_encode_byte_for_byte. | RFC 7468 Appendix B ¶10 (read) | `pem::oversized_and_overfull_inputs_are_bounded` |
| [ok] | Labels are classified by exact comparison: the RFC 7468 section 4 labels, EC PRIVATE KEY (RFC 5915) and RSA PRIVATE KEY (convention, unverified), and the legacy spellings the RFC discourages are not aliases. Depends on: pem::rfc7468_figures_decode_and_re_encode_byte_for_byte. | RFC 7468 §4, §5.1 ¶4, §6 ¶4, §7 ¶4, §8 ¶4 (read); RFC 5915 §4 ¶4 (read); RFC 5958 §5 (read) | `labels::rfc7468_figure_4_labels_are_recognised`; `labels::the_traditional_key_labels_are_recognised`; `labels::legacy_spellings_are_not_aliases_and_matching_is_exact`; `labels::only_the_key_labels_are_private` |

### M2 Private key containers

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [ok] | The OID constants (rsaEncryption, id-ecPublicKey, id-ecDH, id-ecMQV and the five NIST prime curves) equal the arcs the RFCs print, encoded with berkit, and are distinct. Depends on: nothing. | RFC 8017 A.1 ¶3, Appendix C ¶10 (read); RFC 5480 §2.1.1 ¶2, §2.1.1.1, §2.1.2 (read) | `oids::rfc_arcs_encode_to_the_constants`; `oids::constants_are_distinct`; `oids::dotted_text_and_named_curves` |
| [ok] | An RSAPrivateKey (PKCS 1) loads into a neutral struct of nine big-endian numbers equal to what OpenSSL printed, from PKCS 8 and from the traditional PEM, and is refused for a wrong version, a wrong field count, a zero, negative or non-minimal INTEGER, and multi-prime (typed Unsupported). Depends on: base64::base64_is_strict. | RFC 8017 A.1.2 (read) | `key::rsa_loads_from_pkcs8_and_pkcs1_with_the_numbers_openssl_printed`; `key::rsa_pkcs1_refusals`; `key::modulus_bits_counts_from_the_top_bit` |
| [ok] | An ECPrivateKey (SEC1) loads with its curve OID, scalar octets and optional point, from PKCS 8 and from the traditional PEM, for P-256, P-384 and P-521, taking the curve from the key or the enclosing algorithm identifier and refusing a conflict, a missing curve, a wrong version, an empty scalar, a point not starting 02, 03 or 04, parameters other than a namedCurve and misplaced fields. Depends on: key::rsa_pkcs1_refusals. | RFC 5915 §1, §3 (read); RFC 5480 §2.1.1, §2.2 (read) | `key::ec_keys_load_from_pkcs8_and_sec1_with_the_scalar_openssl_printed`; `key::sec1_refusals`; `key::rfc7468_figure_12_is_a_secp256k1_pkcs8_key` |
| [ok] | A PKCS 8 PrivateKeyInfo loads in versions 0 and 1 with attributes skipped and a version 1 publicKey shape-checked, returns RSA and EC keys as neutral structs and any other algorithm as its pieces, and is refused for a higher version, a publicKey in version 0, misplaced fields, wrong RSA or EC parameters and a bad algorithm identifier. Depends on: key::ec_keys_load_from_pkcs8_and_sec1_with_the_scalar_openssl_printed. | RFC 5958 §2, Appendix A (read); RFC 8017 A.1 ¶2 (read) | `key::pkcs8_refusals`; `key::other_algorithms_come_back_as_pieces`; `key::attributes_may_appear_once_and_a_v1_public_key_may_not_be_empty`; `key::the_nesting_bound_is_thirty_two_levels` |
| [ok] | An encrypted key is refused with the typed error Encrypted, whether it is an ENCRYPTED PRIVATE KEY block, an EncryptedPrivateKeyInfo given to the PKCS 8 loader or a legacy Proc-Type block, also inside a bundle. Depends on: key::pkcs8_refusals. | RFC 5958 §3, §5 ¶6 (read); RFC 7468 §11 (read) | `key::encrypted_keys_are_refused_by_name` |
| [ok] | PEM bundles are searched for keys: other blocks are skipped, the first key or every key is returned, a bundle without a key is NoKey, and the label selects the loader. Depends on: key::pkcs8_refusals. | RFC 7468 §2 ¶9, §4 (read) | `key::bundles_skip_other_blocks_and_find_every_key`; `key::labels_select_the_loader` |
| [ok] | Containers are read as strict DER by default and as BER on request (RFC 5958 section 2 says a receiver MUST support BER, RFC 5915 section 4 says SHOULD): indefinite and non-minimal lengths and a constructed privateKey OCTET STRING are accepted only in BER, and what berkit refuses in both modes stays refused. Depends on: key::pkcs8_refusals. | RFC 5958 §2 ¶1, §3 ¶9 (read); RFC 5915 §4 ¶1 (read); `docs/notes/encodings.md` | `key::ber_is_refused_by_default_and_read_on_request`; `key::ber_ec_keys_and_pem_through_options`; `key::ber_does_not_loosen_what_berkit_refuses_in_both_modes` |

### M3 Writers

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [ok] | The writers produce the PKCS 8, PKCS 1 and SEC1 DER and PEM that OpenSSL wrote, byte for byte, for RSA, P-256, P-384 and P-521, and reproduce the RFC 7468 Figure 12 text. Depends on: key::pkcs8_refusals, key::rsa_pkcs1_refusals, pem::encode_wraps_at_64_and_round_trips_every_length. | RFC 5958 §2 ¶1 (read); RFC 5915 §3 ¶5, §4 (read); RFC 7468 §10 (read); `docs/notes/oracles.md` | `write::rsa_writers_reproduce_the_openssl_files_byte_for_byte`; `write::ec_writers_reproduce_the_openssl_files_byte_for_byte`; `write::rfc7468_figure_12_round_trips_through_the_pkcs8_writer` |
| [ok] | The writers match an independent builder on crafted keys, normalise leading zeros, add the sign pad octet, write other algorithms with their pieces and a version 1 publicKey, and refuse a zero number, an invalid curve, an empty scalar, a bad point and a bad parameters element; written keys parse back equal. Depends on: write::rsa_writers_reproduce_the_openssl_files_byte_for_byte. | RFC 8017 A.1.2 (read); RFC 5915 §3 (read); RFC 5958 §2 (read) | `write::crafted_keys_round_trip_and_match_the_independent_builder`; `write::leading_zeros_in_numbers_are_normalised_and_high_bits_get_a_pad_octet`; `write::other_algorithms_are_written_with_their_pieces`; `write::writers_refuse_what_cannot_be_encoded`; `write::written_keys_parse_back_equal` |

### M4 Robustness and secrets

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [ok] | Every strict prefix of every key (DER and PEM text) is refused and every single-bit flip and damaged PEM text is survived without a panic or a hang, under catch_unwind. Depends on: key::pkcs8_refusals. | RFC 7468 §14 ¶1 (read); `docs/notes/robustness.md` | `hostile::every_prefix_of_every_key_is_refused_without_a_panic`; `hostile::every_single_bit_flip_of_every_key_is_survived`; `hostile::damaged_pem_text_is_survived` |
| [ok] | Depth bombs (definite, indefinite, unclosed and constructed OCTET STRING nesting from 1 to 5000 levels), crafted length fields, well-framed inputs of every shape and pathological PEM texts are refused or survived in bounded time. Depends on: hostile::every_prefix_of_every_key_is_refused_without_a_panic. | RFC 7468 Appendix B ¶10 (read); `docs/notes/robustness.md` | `hostile::depth_bombs_from_one_to_five_thousand_levels`; `hostile::crafted_length_fields`; `hostile::well_framed_inputs_of_every_shape_are_refused_without_a_panic`; `hostile::pathological_pem_shapes`; `hostile::random_ascii_text_is_survived` |
| [ok] | Secrets never appear in Debug, alternate Debug or an error: key structs show kinds and public facts, errors carry no input octets, the Secret buffer shows its length, and the best-effort wipe helpers zero their buffers. Depends on: key::pkcs8_refusals. | `docs/notes/secrets.md` | `noleak::the_detector_sees_every_rendering`; `noleak::key_structs_show_no_key_material`; `noleak::loaded_keys_from_files_show_no_key_material`; `noleak::secret_buffers_and_writer_output_show_no_octets`; `noleak::errors_carry_no_input_octets`; `noleak::the_wipe_helpers_zero_what_they_are_given` |

### M5 Not built

Each row is a stub. None is started; each says what blocks it. The rows for the `SubjectPublicKeyInfo` container and the
curve25519 keys were built and moved to M7 (their stubs were filled in, not deleted).

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [open] | Decrypt an EncryptedPrivateKeyInfo protected by PBES2 (PBKDF2 plus an AES-CBC scheme) given a password, returning the PrivateKeyInfo octets, with a typed error for a wrong password. Blocked: it needs PBKDF2, HMAC and a block cipher, which this crate does not have and must not copy; owner decision on a first-party sibling (tlskit has the primitives) or an adapter in tlskit that decrypts and hands the octets to parse_pkcs8; the primitives, with the RFC 8018 text that names them, are in `docs/notes/decryption.md`. Depends on: key::encrypted_keys_are_refused_by_name. | RFC 8018 §5.2, §6.2, Appendix A.2, A.4, B.1, B.2 (read); RFC 5958 §3 (read); `docs/notes/decryption.md` | `encrypted::pbes2_decrypts_an_encrypted_pkcs8_key` |
| [open] | Decrypt a legacy traditional encrypted PEM block (Proc-Type and DEK-Info headers). Blocked like the PBES2 row and further: RFC 7468 excludes headers (section 2), the encapsulated header rules are in RFC 1421 (HISTORIC), and the key derivation OpenSSL uses for the AES and 3DES `DEK-Info` names is not in any RFC read (`docs/notes/decryption.md`). Depends on: key::encrypted_keys_are_refused_by_name. | RFC 1421 §4.6.1.1, §4.6.1.3 (read); RFC 1423 §1.1 (read); RFC 7468 §2 ¶5 (read); RFC 5915 §4 ¶6 and erratum 2698 (read); `docs/notes/decryption.md` | `encrypted::a_legacy_proc_type_pem_block_is_decrypted` |

### M6 Consumer surface

What a consumer needs to name from berkit without depending on it directly.

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [ok] | The berkit types that appear in this crate's public signatures (Error inside KeyError::Der, its ErrorClass, and Mode) are re-exported as pemkit::der::{Error, ErrorClass, Mode} and pemkit::DerError, and are the same types as berkit's, so a consumer needs no direct berkit dependency to match on a KeyError. Depends on: nothing. | `docs/notes/dependencies.md`; `src/der.rs` | `der_reexport::the_reexports_are_berkit_s_own_types`; `der_reexport::a_consumer_can_match_a_key_error_without_naming_berkit` |

### M7 Public keys and the curve25519 keys

The neutral `SubjectPublicKeyInfo` and `RSAPublicKey` containers, and the RFC 8410 private keys. The first and the fourth rows are
the former M5 stubs, filled in; the start of each Obligation is unchanged.

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [ok] | Load and write PKCS 8 keys for Ed25519, Ed448, X25519 and X448 as neutral structs. Built: `CurvePrivate { kind, private_key, public_key }` loads from the OneAsymmetricKey of RFC 5958 with `parameters` absent (a present one is refused), the key wrapped in a CurvePrivateKey OCTET STRING inside the privateKey OCTET STRING, the key and the optional `[1]` publicKey of the fixed length of the algorithm (32, 56, 32, 57), attributes skipped, version 1 exactly when a public key is written; the RFC 8410 section 10.3 examples and OpenSSL's Ed25519, X25519, Ed448 and X448 files load and are written back byte for byte (the example with an attribute is written without the attribute: no field holds it). Depends on: key::other_algorithms_come_back_as_pieces. | RFC 8410 §3, §4, §7, §9, §10.3 (read); RFC 5958 §2 (read); RFC 8032 §5.1.5, §5.2.5, §7 (read); RFC 7748 §5, §6.1, §6.2 (read); `src/key.rs`; `docs/notes/oracles.md` | `curve25519::edwards_and_montgomery_keys_load_and_write`; `curve25519::the_files_openssl_wrote_load_and_are_written_back_byte_for_byte`; `curve25519::a_public_key_makes_version_one_and_round_trips`; `curve25519::the_curve_algorithms_are_told_apart_by_oid_and_other_oids_stay_other` |
| [ok] | The four RFC 8410 OIDs (1.3.101.110 to 113) equal the arcs the RFC prints, are distinct from the others, and `CurveKind` maps OID, name and key length both ways. Depends on: oids::rfc_arcs_encode_to_the_constants. | RFC 8410 §3 ¶10, §9 ¶8, ¶9 (read); RFC 8032 §5.1.5 ¶1, §5.2.5 ¶1, §7 ¶2 (read); RFC 7748 §5 ¶1, §6.1 ¶2, §6.2 ¶2 (read) | `oids::rfc_8410_arcs_encode_to_the_constants`; `oids::curve_kinds_know_their_oids_lengths_and_names` |
| [ok] | An RFC 8410 key is refused for present parameters, a wrong key or public key length, a key not wrapped in a CurvePrivateKey (bare, an INTEGER, trailing octets, a pair, empty), a public key with unused bits or in version 0 and a version above 1; a constructed wrapper is read only in BER; bundles keep order; the writer refuses what cannot be encoded and what it writes parses back equal. Depends on: curve25519::edwards_and_montgomery_keys_load_and_write. | RFC 8410 §3 ¶7, §4 ¶4, §7 ¶5 (read); RFC 5958 §2 ¶1, ¶15 (read) | `curve25519::curve_keys_are_refused_when_malformed`; `curve25519::ber_reads_a_constructed_wrapper_and_der_does_not`; `curve25519::curve_keys_in_a_bundle_are_found_in_order`; `curve25519::curve_writers_refuse_what_cannot_be_encoded` |
| [ok] | Parse a SubjectPublicKeyInfo (PUBLIC KEY) into algorithm OID, parameters and key bits, and write it, for RSA and EC. Built: `PublicKeyInfo { algorithm_oid, parameters, key_bits }` is a neutral container (the key bits are not interpreted: typed access is `x509kit`'s), read in strict DER or BER and written as DER; RFC 7468 Figure 15, the RFC 8410 Ed25519 public key and OpenSSL's RSA, P-256, P-384, P-521, Ed25519, X25519, Ed448 and X448 files parse and are written back byte for byte, and any algorithm with keys of every DER length class round trips. Depends on: pem::rfc7468_figures_decode_and_re_encode_byte_for_byte. | RFC 7468 §13 (read); RFC 5280 §4.1.2.7, Appendix A.1 ¶81, ¶88 (read); RFC 5480 §2.1.1 (read); RFC 8410 §4 (read); `src/spki.rs`; `docs/notes/spki.md`; `docs/notes/oracles.md` | `spki::a_subject_public_key_info_parses_and_writes`; `spki::the_public_keys_openssl_wrote_round_trip_byte_for_byte`; `spki::any_algorithm_round_trips_with_keys_of_every_length_class` |
| [ok] | A SubjectPublicKeyInfo is built from neutral parts (RSA numbers with NULL parameters, an EC curve OID and point, an RFC 8410 key without parameters) and equals what OpenSSL wrote; the builders and the writer refuse a zero number, a bad curve OID, a bad point, a wrong key length, empty key bits, a bad algorithm OID and parameters that are not one well formed element. Depends on: spki::a_subject_public_key_info_parses_and_writes. | RFC 8017 A.1 ¶2, A.1.1 (read); RFC 5480 §2.1.1 ¶5, §2.2 (read); RFC 8410 §3 ¶7, §4 ¶4 (read) | `spki::public_keys_are_built_from_neutral_parts`; `spki::spki_writers_refuse_what_cannot_be_encoded` |
| [ok] | The parser refuses a SubjectPublicKeyInfo that is not a SEQUENCE of an AlgorithmIdentifier and a BIT STRING, has fields out of order, an algorithm without a valid OID or with more than one parameters element, a BIT STRING with unused bits or no octets, trailing or missing octets; a constructed BIT STRING and indefinite lengths only in BER. Depends on: spki::a_subject_public_key_info_parses_and_writes. | RFC 5280 A.1 ¶81, ¶88 (read); RFC 7468 §13 ¶1 (read) | `spki::spki_refusals` |
| [ok] | The bare RSAPublicKey (RSA PUBLIC KEY, a convention no RFC read names) loads as two positive integers, is refused for any other shape, comes back from the PEM reader as the rsaEncryption SubjectPublicKeyInfo holding it, and bundles keep the order of their public keys and skip everything else. Depends on: spki::a_subject_public_key_info_parses_and_writes. | RFC 8017 A.1.1 (read); RFC 7468 §13 (read) | `spki::an_rsa_public_key_block_and_bundles_of_public_keys` |
| [ok] | Every strict prefix of every public key (DER and PEM text) is refused, every single-bit flip and damaged PEM text is survived under catch_unwind, and depth bombs, crafted lengths and well-framed shapes in the RFC 8410 packages and the public key containers are refused or survived in bounded time. Depends on: hostile::every_prefix_of_every_key_is_refused_without_a_panic. | `docs/notes/robustness.md` | `hostile::every_prefix_and_bit_flip_and_damaged_text_of_every_public_key_is_survived`; `hostile::curve_and_public_key_parsers_survive_depth_bombs_shapes_and_lengths` |
| [ok] | The new secret type, `CurvePrivate`, shows only its kind and whether a public key is present in Debug and alternate Debug, alone, inside a PrivateKey and in the writer's output buffer, and no error about a curve key carries input octets. Depends on: noleak::key_structs_show_no_key_material. | `docs/notes/secrets.md` | `noleak::curve_keys_show_no_key_material` |

## Open decisions for the owner

- **D1 Decryption (rows M5-1 and M5-2).** Options: a path dependency on a first-party crypto sibling (`tlskit` has no PBKDF2 today), or keep `pemkit` decrypt-free and let the consumer decrypt then call `parse_pkcs8`. Today: refused with `KeyError::Encrypted`. Recorded 2026-12-04 from the owner's brief for this revision: `pemkit` implements no cryptography and depends on no crypto crate, so both rows stay `[open]` with their ignored stubs until a crypto sibling exists and the owner chooses; `docs/notes/decryption.md` lists the primitives that sibling would have to provide (and what is not an RFC).
- **D2 BER default.** Strict DER is the default although RFC 5958 section 2 says a receiver MUST support BER; BER is one `Options` field away (`docs/notes/encodings.md`).
- **D3 EC parameters inside PKCS 8.** The writer omits the inner `parameters` (as OpenSSL does) and the SEC1 writer includes them; RFC 5915 section 3 says conforming implementations "MUST always include" them (`docs/notes/encodings.md`).
- **D4 Name and publishing.** `publish = false` until `python names.py --crates pemkit` confirms the name is free.
- **D5 `RSA PRIVATE KEY`.** Recognised on convention; no RFC read names it (`docs/notes/pem.md`).
- **D6 Public key interpretation.** `pemkit` parses and writes the `SubjectPublicKeyInfo` and `RSAPublicKey` containers as neutral pieces and does not interpret the key bits (RSA numbers from a SubjectPublicKeyInfo, a curve from the parameters, a point on the curve); `x509kit` has the typed accessors and must not be a dependency (`docs/notes/spki.md`). The label `RSA PUBLIC KEY` is a convention like `RSA PRIVATE KEY` (D5).
