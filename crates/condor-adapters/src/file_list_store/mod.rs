pub mod fake;

use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter};
use std::path::PathBuf;

use condor_engine::{ListSnapshot, ListStore, StoreError};

use crate::list_file;

/// Keeps the list in one file. A save writes a temporary file and renames it over the old
/// one, so a crash mid-write never leaves a half list.
#[derive(Debug, Clone)]
pub struct FileListStore {
    path: PathBuf,
}

impl FileListStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    fn write_then_rename(&self, snapshot: &ListSnapshot) -> io::Result<()> {
        let temporary = self.path.with_extension("tmp");
        let file = File::create(&temporary)?;
        list_file::write(snapshot, BufWriter::new(&file))?;
        file.sync_all()?;
        fs::rename(&temporary, &self.path)
    }
}

impl ListStore for FileListStore {
    fn load(&self) -> Result<Option<ListSnapshot>, StoreError> {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(StoreError::Unreadable),
        };
        match list_file::read(BufReader::new(file)) {
            Ok(Some(snapshot)) => Ok(Some(snapshot)),
            Ok(None) | Err(_) => Err(StoreError::Unreadable),
        }
    }

    fn save(&mut self, snapshot: &ListSnapshot) -> Result<(), StoreError> {
        self.write_then_rename(snapshot)
            .map_err(|_| StoreError::Unwritable)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use condor_engine::{DomainHash, ThreatList};

    use super::*;
    use crate::test_dir::test_dir;

    fn snapshot(version: u64) -> ListSnapshot {
        ListSnapshot {
            version,
            published_at: 1_797_120_000,
            list: ThreatList::new(vec![DomainHash(version)], vec![]),
        }
    }

    #[test]
    fn loads_what_it_saved() {
        let mut store = FileListStore::new(test_dir("roundtrip").join("list"));
        store.save(&snapshot(1)).unwrap();
        store.save(&snapshot(2)).unwrap();
        assert_eq!(store.load(), Ok(Some(snapshot(2))));
    }

    #[test]
    fn has_nothing_before_the_first_save() {
        let store = FileListStore::new(test_dir("empty").join("list"));
        assert_eq!(store.load(), Ok(None));
    }

    #[test]
    fn leaves_no_temporary_file_behind() {
        let dir = test_dir("temporary");
        let mut store = FileListStore::new(dir.join("list"));
        store.save(&snapshot(1)).unwrap();
        let names: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, ["list"]);
    }

    #[test]
    fn a_damaged_file_is_unreadable() {
        let dir = test_dir("damaged");
        fs::write(dir.join("list"), "condor-list 1\nversion").unwrap();
        assert_eq!(
            FileListStore::new(dir.join("list")).load(),
            Err(StoreError::Unreadable)
        );
    }

    #[test]
    fn a_missing_folder_is_unwritable() {
        let mut store = FileListStore::new(test_dir("missing").join("no-such-dir").join("list"));
        assert_eq!(store.save(&snapshot(1)), Err(StoreError::Unwritable));
    }
}
