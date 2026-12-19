pub mod fake;

use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

use condor_engine::{ListSnapshot, ListSource, SourceError};

use crate::list_file;

/// Reads the published list from a file shipped with the app. `condor-backend` does not
/// distribute signed lists yet; the HTTP source replaces this one when it does.
#[derive(Debug, Clone)]
pub struct FileListSource {
    path: PathBuf,
}

impl FileListSource {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl ListSource for FileListSource {
    fn fetch(&mut self) -> Result<ListSnapshot, SourceError> {
        let file = File::open(&self.path).map_err(|_| SourceError::Unavailable)?;
        match list_file::read(BufReader::new(file)) {
            Ok(Some(snapshot)) => Ok(snapshot),
            Ok(None) | Err(_) => Err(SourceError::Malformed),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::fs;

    use condor_domain::{Domain, DomainHash};

    use super::*;
    use crate::test_dir::test_dir;

    const TEST_LIST: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/lists/test-list.txt"
    );

    #[test]
    fn reads_the_test_list() {
        let snapshot = FileListSource::new(TEST_LIST).fetch().unwrap();
        assert_eq!(snapshot.version, 1);
        assert_eq!(snapshot.list.blocked_count(), 4);
    }

    /// The test list names each entry in a comment; the hash below it must be that name's.
    #[test]
    fn the_test_list_hashes_match_their_names() {
        let text = fs::read_to_string(TEST_LIST).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let mut checked = 0;
        for pair in lines.windows(2) {
            let (Some(name), Some(hex)) =
                (pair[0].strip_prefix("# "), pair[1].strip_prefix("block "))
            else {
                continue;
            };
            assert!(name.ends_with(".test"), "{name} is not a reserved name");
            let expected = DomainHash::from(&Domain::parse(name).unwrap());
            assert_eq!(format!("{:016x}", expected.0), hex, "{name}");
            checked += 1;
        }
        assert_eq!(checked, 4);
    }

    #[test]
    fn the_shipped_list_blocks_the_test_domains_and_no_official_one() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/threat-list.txt");
        let snapshot = FileListSource::new(path).fetch().unwrap();
        // Phones that stored the test list, version 1, must take this one.
        assert!(snapshot.replaces(Some(1)));
        let blocked = |name| {
            let domain = Domain::parse(name).unwrap();
            snapshot.list.is_blocked(DomainHash::from(&domain))
        };
        assert!(blocked("pagos-banco.test"));
        assert!(blocked("registrocivil-gob.com"));
        for official in ["bancolombia.com", "registrocivil.gob.ec", "vercel.app"] {
            assert!(!blocked(official), "{official}");
        }
    }

    #[test]
    fn a_missing_file_is_unavailable() {
        let mut source = FileListSource::new(test_dir("source-missing").join("list"));
        assert_eq!(source.fetch(), Err(SourceError::Unavailable));
    }

    #[test]
    fn a_file_in_another_format_is_malformed() {
        let dir = test_dir("source-malformed");
        fs::write(dir.join("list"), "{\"version\": 1}").unwrap();
        assert_eq!(
            FileListSource::new(dir.join("list")).fetch(),
            Err(SourceError::Malformed)
        );
    }
}
