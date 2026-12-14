use std::collections::{HashSet, VecDeque};

use crate::DomainHash;

/// Registrable domains already sent for review, so each goes once. Bounded: past `capacity`
/// the oldest is forgotten (and may be sent again, which the server deduplicates).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeenDomains {
    order: VecDeque<DomainHash>,
    set: HashSet<DomainHash>,
    capacity: usize,
}

impl SeenDomains {
    pub fn new(capacity: usize) -> Self {
        Self::from_hashes(capacity, [])
    }

    /// Oldest first, as [`Self::hashes`] yields them.
    pub fn from_hashes(capacity: usize, hashes: impl IntoIterator<Item = DomainHash>) -> Self {
        let mut seen = Self {
            order: VecDeque::new(),
            set: HashSet::new(),
            capacity,
        };
        for hash in hashes {
            seen.insert(hash);
        }
        seen
    }

    pub fn contains(&self, hash: DomainHash) -> bool {
        self.set.contains(&hash)
    }

    pub fn insert(&mut self, hash: DomainHash) {
        if !self.set.insert(hash) {
            return;
        }
        self.order.push_back(hash);
        while self.order.len() > self.capacity {
            if let Some(oldest) = self.order.pop_front() {
                self.set.remove(&oldest);
            }
        }
    }

    pub fn hashes(&self) -> impl Iterator<Item = DomainHash> + '_ {
        self.order.iter().copied()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_each_hash_once() {
        let mut seen = SeenDomains::new(4);
        seen.insert(DomainHash(1));
        seen.insert(DomainHash(1));
        assert!(seen.contains(DomainHash(1)));
        assert_eq!(seen.len(), 1);
    }

    #[test]
    fn forgets_the_oldest_past_its_capacity() {
        let seen = SeenDomains::from_hashes(2, [DomainHash(1), DomainHash(2), DomainHash(3)]);
        assert!(!seen.contains(DomainHash(1)));
        assert_eq!(
            seen.hashes().collect::<Vec<_>>(),
            [DomainHash(2), DomainHash(3)]
        );
    }
}
