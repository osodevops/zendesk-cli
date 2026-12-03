//! SHA-256 as lowercase hex, for values that are persisted or compared across versions:
//! keyring refresh lock-file names and pagination checkpoint fingerprints.

use sha2::{Digest, Sha256};

/// Lowercase hex, two digits per byte: the text `{:x}` produced for sha2 0.10 digests.
#[must_use]
pub fn to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// SHA-256 of `bytes` as 64 lowercase hex digits.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    to_hex(&Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_published_test_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn the_default_profile_keeps_its_refresh_lock_name() {
        // auth/refresh.rs names keyring refresh locks `<sha256_hex(profile)>.lock`; releases that
        // disagree on the name would not serialize each other's refreshes.
        assert_eq!(
            sha256_hex(b"default"),
            "37a8eec1ce19687d132fe29051dca629d164e2c4958ba141d5f4133a33f0688f"
        );
    }

    #[test]
    fn keeps_leading_zeros() {
        assert_eq!(to_hex(&[0x00, 0x0f, 0xa0, 0xff]), "000fa0ff");
        assert_eq!(to_hex(&[]), "");
    }
}
