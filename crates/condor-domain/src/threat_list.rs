use crate::DomainHash;

/// Hashes of blocked domains plus the official domains that must never be blocked.
/// Both are kept sorted and deduplicated so lookups are a binary search (CO-3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ThreatList {
    blocked: Vec<DomainHash>,
    exceptions: Vec<DomainHash>,
}

impl ThreatList {
    pub fn new(blocked: Vec<DomainHash>, exceptions: Vec<DomainHash>) -> Self {
        Self {
            blocked: sorted_unique(blocked),
            exceptions: sorted_unique(exceptions),
        }
    }

    pub fn is_blocked(&self, hash: DomainHash) -> bool {
        self.blocked.binary_search(&hash).is_ok()
    }

    pub fn is_exception(&self, hash: DomainHash) -> bool {
        self.exceptions.binary_search(&hash).is_ok()
    }

    pub fn blocked_count(&self) -> usize {
        self.blocked.len()
    }

    pub fn blocked(&self) -> &[DomainHash] {
        &self.blocked
    }

    pub fn exceptions(&self) -> &[DomainHash] {
        &self.exceptions
    }
}

fn sorted_unique(mut hashes: Vec<DomainHash>) -> Vec<DomainHash> {
    hashes.sort_unstable();
    hashes.dedup();
    hashes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_hashes_given_in_any_order() {
        let list = ThreatList::new(vec![DomainHash(30), DomainHash(10), DomainHash(20)], vec![]);
        assert!(list.is_blocked(DomainHash(10)));
        assert!(list.is_blocked(DomainHash(30)));
        assert!(!list.is_blocked(DomainHash(15)));
    }

    #[test]
    fn counts_duplicates_once() {
        let list = ThreatList::new(vec![DomainHash(7), DomainHash(7), DomainHash(3)], vec![]);
        assert_eq!(list.blocked_count(), 2);
    }

    #[test]
    fn keeps_exceptions_apart_from_blocked() {
        let list = ThreatList::new(vec![DomainHash(1)], vec![DomainHash(2)]);
        assert!(list.is_exception(DomainHash(2)));
        assert!(!list.is_exception(DomainHash(1)));
        assert!(!list.is_blocked(DomainHash(2)));
    }
}
