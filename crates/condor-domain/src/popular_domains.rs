use crate::{Domain, DomainHash};

/// The first line of the file.
pub const POPULAR_HEADER: &[u8] = b"condor-popular 1\n";
const HEADER: &[u8] = POPULAR_HEADER;

/// Registrable domains so widely visited that sending them would say nothing about fraud,
/// only about the person. Kept as the first 4 bytes of their [`DomainHash`], sorted: a
/// quarter of a million fit in 1 MB, and a collision only ever keeps a domain on the phone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PopularDomains(Vec<u32>);

impl PopularDomains {
    pub fn new(domains: &[Domain]) -> Self {
        let mut prefixes: Vec<u32> = domains
            .iter()
            .map(|domain| prefix(DomainHash::from(domain)))
            .collect();
        prefixes.sort_unstable();
        prefixes.dedup();
        Self(prefixes)
    }

    /// Reads the bundled file: a `condor-popular 1` line, then big-endian `u32`s, sorted.
    /// `None` for anything else, including an empty set: without it every domain would look rare.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let body = bytes.strip_prefix(HEADER)?;
        if body.len() % 4 != 0 {
            return None;
        }
        let prefixes: Vec<u32> = body
            .as_chunks::<4>()
            .0
            .iter()
            .map(|chunk| u32::from_be_bytes(*chunk))
            .collect();
        Self::from_prefixes(prefixes)
    }

    /// The prefixes as stored after the header, for a reader that streams the file instead of
    /// holding it twice. `None` unless strictly sorted and non-empty.
    pub fn from_prefixes(prefixes: Vec<u32>) -> Option<Self> {
        let sorted = prefixes.windows(2).all(|pair| pair[0] < pair[1]);
        (sorted && !prefixes.is_empty()).then_some(Self(prefixes))
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER.len() + self.0.len() * 4);
        bytes.extend_from_slice(HEADER);
        for prefix in &self.0 {
            bytes.extend_from_slice(&prefix.to_be_bytes());
        }
        bytes
    }

    pub fn contains(&self, hash: DomainHash) -> bool {
        self.0.binary_search(&prefix(hash)).is_ok()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn prefix(hash: DomainHash) -> u32 {
    (hash.0 >> 32) as u32
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn domains(names: &[&str]) -> Vec<Domain> {
        names
            .iter()
            .map(|name| Domain::parse(name).unwrap())
            .collect()
    }

    #[test]
    fn finds_its_domains_and_only_them() {
        let popular = PopularDomains::new(&domains(&["google.com", "example.com"]));
        let hash = |name| DomainHash::from(&Domain::parse(name).unwrap());
        assert!(popular.contains(hash("example.com")));
        assert!(!popular.contains(hash("tienda-nueva.test")));
    }

    #[test]
    fn survives_encoding() {
        let popular = PopularDomains::new(&domains(&["b.com", "a.com", "a.com"]));
        assert_eq!(popular.len(), 2);
        assert_eq!(PopularDomains::decode(&popular.encode()), Some(popular));
    }

    #[test]
    fn rejects_anything_but_a_sorted_non_empty_file() {
        let good = PopularDomains::new(&domains(&["b.com", "a.com"])).encode();
        let mut unsorted = HEADER.to_vec();
        unsorted.extend_from_slice(&[0, 0, 0, 2, 0, 0, 0, 1]);
        for bytes in [
            &b""[..],
            HEADER,
            &good[..good.len() - 1],
            &unsorted,
            b"condor-popular 2\n\0\0\0\x01",
        ] {
            assert_eq!(PopularDomains::decode(bytes), None, "{bytes:?}");
        }
    }
}
