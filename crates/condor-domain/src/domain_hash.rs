use sha2::{Digest, Sha256};

/// First 8 bytes of the SHA-256 of a normalized domain, read as big-endian `u64`.
/// Must match how `condor-backend` builds the list (DI-2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DomainHash(pub u64);

impl DomainHash {
    pub(crate) fn of(normalized_name: &str) -> Self {
        let digest = Sha256::digest(normalized_name.as_bytes());
        let mut first = [0u8; 8];
        first.copy_from_slice(&digest[..8]);
        Self(u64::from_be_bytes(first))
    }
}

impl From<&crate::Domain> for DomainHash {
    fn from(domain: &crate::Domain) -> Self {
        Self::of(domain.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_first_eight_bytes_of_sha256_big_endian() {
        // sha256("example.com") = a379a6f6eeafb9a5 5e378c11...
        assert_eq!(
            DomainHash::of("example.com"),
            DomainHash(0xa379_a6f6_eeaf_b9a5)
        );
    }
}
