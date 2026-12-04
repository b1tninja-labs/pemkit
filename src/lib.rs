//! First-party Rust PEM (RFC 7468) and private-key container reading and writing (PKCS#8, PKCS#1, SEC1), no I/O and no third-party dependency, built on berkit.

/// The name of this crate, as Cargo knows it.
#[must_use]
pub const fn name() -> &'static str {
    env!("CARGO_PKG_NAME")
}

#[cfg(test)]
mod tests {
    #[test]
    fn name_is_the_package_name() {
        assert_eq!(super::name(), "pemkit");
    }
}
