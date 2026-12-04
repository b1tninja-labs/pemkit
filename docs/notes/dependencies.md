# Dependencies

`pemkit` has one dependency, the first-party sibling crate `berkit` (ASN.1 BER and DER, `no_std`, no allocation), and
nothing else, `dev-dependencies` included (owner rule, 2026-12-04). It is declared as

    berkit = { path = "../berkit/crates/berkit" }

the portfolio convention (`tlskit-der` writes `../../berkit/crates/berkit` from one level deeper). It needs a **sibling
checkout**: `berkit` cloned next to `pemkit` as `../berkit`. A git worktree of `pemkit` outside `D:\code` cannot resolve
that path unless a `berkit` directory sits beside the worktree; the build worktree here used an existing clone of
`berkit` at the same commit (377f1be) placed next to it.

CI: `actions/checkout` refuses a `path` outside `$GITHUB_WORKSPACE`, so each job checks `pemkit` into `pemkit/` and `berkit`
into `berkit/` (siblings inside the workspace) and runs cargo with `working-directory: pemkit`. `tests/nostd.rs` checks the
declared path, the three `repository: b1tninja-labs/berkit` checkouts and the working directory. The repository
`b1tninja-labs/berkit` is public per `tlskit`'s note; not re-checked.

`pemkit` must **not** depend on `tlskit`: it returns neutral structs, and `tlskit-der` converts them (`docs/notes/tlskit-der-move.md`).
`nostd::nothing_in_src_names_tlskit` and `nostd::manifest_has_no_third_party_dependency` enforce it. `Cargo.lock` is committed.

berkit surface used: `Tlv::parse_exact` and `children` (both `Mode`s), `Limits`, `integer::{decode, encode_magnitude}`,
`bitstring::BitString`, `oid::ObjectIdentifier` and the OID encoder (tests), `tlv::{encoded_len, write_tlv}`, `tag`.
