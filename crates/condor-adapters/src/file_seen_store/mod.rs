pub mod fake;

use std::fs;
use std::io;
use std::path::PathBuf;

use condor_engine::{DomainHash, QueueError, SeenDomains, SeenStore};

/// How many registrable domains are remembered as sent: 32 KB on disk.
pub const CAPACITY: usize = 4_096;

/// The hashes of the domains already sent, oldest first, as big-endian `u64`s in one file.
/// Only the tunnel writes it.
#[derive(Debug, Clone)]
pub struct FileSeenStore {
    path: PathBuf,
}

impl FileSeenStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl SeenStore for FileSeenStore {
    fn load(&self) -> Result<SeenDomains, QueueError> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(_) => return Err(QueueError::Unreadable),
        };
        let hashes = bytes
            .as_chunks::<8>()
            .0
            .iter()
            .map(|chunk| DomainHash(u64::from_be_bytes(*chunk)));
        Ok(SeenDomains::from_hashes(CAPACITY, hashes))
    }

    fn save(&mut self, seen: &SeenDomains) -> Result<(), QueueError> {
        let bytes: Vec<u8> = seen
            .hashes()
            .flat_map(|hash| hash.0.to_be_bytes())
            .collect();
        let temporary = self.path.with_extension("tmp");
        fs::write(&temporary, bytes)
            .and_then(|()| fs::rename(&temporary, &self.path))
            .map_err(|_| QueueError::Unwritable)
    }

    fn clear(&mut self) -> Result<(), QueueError> {
        match fs::remove_file(&self.path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(QueueError::Unwritable),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::test_dir::test_dir;

    #[test]
    fn loads_what_it_saved_in_order() {
        let path = test_dir("seen").join("seen-domains");
        let mut store = FileSeenStore::new(&path);
        assert!(store.load().unwrap().is_empty());
        let seen = SeenDomains::from_hashes(CAPACITY, [DomainHash(2), DomainHash(1)]);
        store.save(&seen).unwrap();
        assert_eq!(store.load(), Ok(seen));
        store.clear().unwrap();
        assert!(!path.exists());
    }
}
