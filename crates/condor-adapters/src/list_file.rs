//! The list's file format, shared by the store and the bundled source:
//!
//! ```text
//! condor-list 1
//! version 3
//! published 1797120000
//! # a comment, ignored
//! block 9794031845134fdb
//! except 7fee8138ed1dd3ff
//! ```
//!
//! Hashes are the 16 hex digits of the big-endian `u64` (CO-3).

use std::io::{self, BufRead, Write};

use condor_engine::{DomainHash, ListSnapshot, ThreatList};

const HEADER: &str = "condor-list 1";

/// `None` when the bytes are not a list in this format.
pub(crate) fn read(input: impl BufRead) -> io::Result<Option<ListSnapshot>> {
    let mut lines = input.lines();
    if lines.next().transpose()?.as_deref() != Some(HEADER) {
        return Ok(None);
    }
    let mut version = None;
    let mut published_at = None;
    let mut blocked = Vec::new();
    let mut exceptions = Vec::new();
    for line in lines {
        let line = line?;
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once(' ') else {
            return Ok(None);
        };
        let parsed = match key {
            "version" => value.parse().ok().map(|v| version = Some(v)),
            "published" => value.parse().ok().map(|v| published_at = Some(v)),
            "block" => hash(value).map(|h| blocked.push(h)),
            "except" => hash(value).map(|h| exceptions.push(h)),
            _ => None,
        };
        if parsed.is_none() {
            return Ok(None);
        }
    }
    let (Some(version), Some(published_at)) = (version, published_at) else {
        return Ok(None);
    };
    Ok(Some(ListSnapshot {
        version,
        published_at,
        list: ThreatList::new(blocked, exceptions),
    }))
}

pub(crate) fn write(snapshot: &ListSnapshot, mut out: impl Write) -> io::Result<()> {
    writeln!(out, "{HEADER}")?;
    writeln!(out, "version {}", snapshot.version)?;
    writeln!(out, "published {}", snapshot.published_at)?;
    for hash in snapshot.list.blocked() {
        writeln!(out, "block {:016x}", hash.0)?;
    }
    for hash in snapshot.list.exceptions() {
        writeln!(out, "except {:016x}", hash.0)?;
    }
    out.flush()
}

fn hash(hex: &str) -> Option<DomainHash> {
    if hex.len() != 16 {
        return None;
    }
    u64::from_str_radix(hex, 16).ok().map(DomainHash)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn snapshot() -> ListSnapshot {
        ListSnapshot {
            version: 3,
            published_at: 1_797_120_000,
            list: ThreatList::new(
                vec![DomainHash(0x9794_0318_4513_4fdb), DomainHash(1)],
                vec![DomainHash(u64::MAX)],
            ),
        }
    }

    fn parsed(text: &str) -> Option<ListSnapshot> {
        read(text.as_bytes()).unwrap()
    }

    #[test]
    fn reads_what_it_writes() {
        let mut bytes = Vec::new();
        write(&snapshot(), &mut bytes).unwrap();
        assert_eq!(read(bytes.as_slice()).unwrap(), Some(snapshot()));
    }

    #[test]
    fn reads_comments_and_blank_lines() {
        let text = "condor-list 1\nversion 3\npublished 1797120000\n\n# x\nblock 0000000000000001\nblock 9794031845134fdb\nexcept ffffffffffffffff\n";
        assert_eq!(parsed(text), Some(snapshot()));
    }

    #[test]
    fn rejects_anything_else() {
        for text in [
            "",
            "condor-list 2\nversion 1\npublished 0\n",
            "condor-list 1\npublished 0\n",
            "condor-list 1\nversion 1\n",
            "condor-list 1\nversion x\npublished 0\n",
            "condor-list 1\nversion 1\npublished 0\nblock 12\n",
            "condor-list 1\nversion 1\npublished 0\nblock zz94031845134fdb\n",
            "condor-list 1\nversion 1\npublished 0\nallow 9794031845134fdb\n",
            "condor-list 1\nversion 1\npublished 0\nblock\n",
        ] {
            assert_eq!(parsed(text), None, "{text:?}");
        }
    }
}
