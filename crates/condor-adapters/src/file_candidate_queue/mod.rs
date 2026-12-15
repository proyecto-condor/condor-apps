pub mod fake;

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

use condor_engine::{Candidate, CandidateQueue, CandidateSource, Domain, QueueError};

/// Enough for weeks of rare domains; the oldest goes first.
const CAPACITY: usize = 500;

/// One file per source in a folder the app's processes share (the App Group on iOS), one
/// candidate per line: `hour<TAB>domain[<TAB>url]`. Every change holds an exclusive lock on
/// `candidates.lock` and replaces the file whole (temporary file + rename).
#[derive(Debug, Clone)]
pub struct FileCandidateQueue {
    folder: PathBuf,
}

impl FileCandidateQueue {
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    fn path(&self, source: CandidateSource) -> PathBuf {
        self.folder.join(match source {
            CandidateSource::Browsing => "candidates-browsing",
            CandidateSource::Sms => "candidates-sms",
        })
    }

    fn locked<T>(&self, change: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.folder.join("candidates.lock"))?;
        lock.lock()?;
        let result = change();
        lock.unlock()?;
        result
    }

    fn update(
        &self,
        source: CandidateSource,
        change: impl FnOnce(&mut Vec<Candidate>),
    ) -> io::Result<()> {
        let path = self.path(source);
        self.locked(|| {
            let mut candidates = read(&path)?;
            change(&mut candidates);
            write(&path, &candidates)
        })
    }
}

impl CandidateQueue for FileCandidateQueue {
    fn push(&mut self, source: CandidateSource, candidate: &Candidate) -> Result<(), QueueError> {
        self.update(source, |candidates| {
            candidates.push(candidate.clone());
            let excess = candidates.len().saturating_sub(CAPACITY);
            candidates.drain(..excess);
        })
        .map_err(|_| QueueError::Unwritable)
    }

    fn pending(&self, source: CandidateSource, max: usize) -> Result<Vec<Candidate>, QueueError> {
        let path = self.path(source);
        self.locked(|| read(&path))
            .map(|mut candidates| {
                candidates.truncate(max);
                candidates
            })
            .map_err(|_| QueueError::Unreadable)
    }

    fn remove(&mut self, source: CandidateSource, sent: &[Candidate]) -> Result<(), QueueError> {
        if sent.is_empty() {
            return Ok(());
        }
        self.update(source, |candidates| {
            candidates.retain(|candidate| !sent.contains(candidate));
        })
        .map_err(|_| QueueError::Unwritable)
    }

    fn clear(&mut self, source: CandidateSource) -> Result<(), QueueError> {
        let path = self.path(source);
        self.locked(|| match fs::remove_file(&path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        })
        .map_err(|_| QueueError::Unwritable)
    }
}

/// A line it cannot read is skipped: one damaged entry must not block the rest.
fn read(path: &Path) -> io::Result<Vec<Candidate>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    Ok(text.lines().filter_map(parse_line).collect())
}

fn parse_line(line: &str) -> Option<Candidate> {
    let mut fields = line.split('\t');
    let hour = fields.next()?.parse().ok()?;
    let domain = Domain::parse(fields.next()?).ok()?;
    let url = fields.next().map(str::to_owned);
    Some(Candidate { domain, url, hour })
}

fn write(path: &Path, candidates: &[Candidate]) -> io::Result<()> {
    if candidates.is_empty() {
        return match fs::remove_file(path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        };
    }
    let temporary = path.with_extension("tmp");
    let file = File::create(&temporary)?;
    let mut out = BufWriter::new(&file);
    for candidate in candidates {
        write!(out, "{}\t{}", candidate.hour, candidate.domain.as_str())?;
        if let Some(url) = &candidate.url {
            write!(out, "\t{url}")?;
        }
        writeln!(out)?;
    }
    out.flush()?;
    drop(out);
    file.sync_all()?;
    fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::test_dir::test_dir;

    fn candidate(name: &str, url: Option<&str>) -> Candidate {
        Candidate::new(Domain::parse(name).unwrap(), url.map(str::to_owned), 7_200)
    }

    #[test]
    fn keeps_candidates_per_source_between_runs() {
        let dir = test_dir("queue-roundtrip");
        let browsing = candidate("tienda-nueva.test", None);
        let sms = candidate("pagos-banco.test", Some("https://pagos-banco.test/x?a=1"));
        let mut queue = FileCandidateQueue::new(&dir);
        queue.push(CandidateSource::Browsing, &browsing).unwrap();
        queue.push(CandidateSource::Sms, &sms).unwrap();

        let again = FileCandidateQueue::new(&dir);
        assert_eq!(
            again.pending(CandidateSource::Browsing, 10),
            Ok(vec![browsing])
        );
        assert_eq!(again.pending(CandidateSource::Sms, 10), Ok(vec![sms]));
    }

    #[test]
    fn is_bounded_and_drops_the_oldest() {
        let mut queue = FileCandidateQueue::new(test_dir("queue-bounded"));
        for i in 0..CAPACITY + 5 {
            queue
                .push(
                    CandidateSource::Browsing,
                    &candidate(&format!("s{i}.test"), None),
                )
                .unwrap();
        }
        let pending = queue
            .pending(CandidateSource::Browsing, CAPACITY * 2)
            .unwrap();
        assert_eq!(pending.len(), CAPACITY);
        assert_eq!(pending[0].domain.as_str(), "s5.test");
    }

    #[test]
    fn removes_only_what_was_sent() {
        let mut queue = FileCandidateQueue::new(test_dir("queue-remove"));
        let (a, b) = (candidate("a.test", None), candidate("b.test", None));
        queue.push(CandidateSource::Browsing, &a).unwrap();
        queue.push(CandidateSource::Browsing, &b).unwrap();
        queue.remove(CandidateSource::Browsing, &[a]).unwrap();
        assert_eq!(queue.pending(CandidateSource::Browsing, 10), Ok(vec![b]));
    }

    #[test]
    fn clearing_deletes_the_file() {
        let dir = test_dir("queue-clear");
        let mut queue = FileCandidateQueue::new(&dir);
        queue
            .push(CandidateSource::Browsing, &candidate("a.test", None))
            .unwrap();
        queue.clear(CandidateSource::Browsing).unwrap();
        queue.clear(CandidateSource::Browsing).unwrap();
        assert!(!dir.join("candidates-browsing").exists());
        assert_eq!(queue.pending(CandidateSource::Browsing, 10), Ok(vec![]));
    }

    #[test]
    fn skips_a_damaged_line() {
        let dir = test_dir("queue-damaged");
        fs::write(dir.join("candidates-browsing"), "x\tbad\n7200\ta.test\n").unwrap();
        let queue = FileCandidateQueue::new(&dir);
        assert_eq!(
            queue.pending(CandidateSource::Browsing, 10),
            Ok(vec![candidate("a.test", None)])
        );
    }

    #[test]
    fn a_missing_folder_is_unwritable() {
        let mut queue = FileCandidateQueue::new(test_dir("queue-missing").join("nope"));
        assert_eq!(
            queue.push(CandidateSource::Browsing, &candidate("a.test", None)),
            Err(QueueError::Unwritable)
        );
    }
}
