//! Writes the list the apps ship from domains on stdin, one per line. Run by
//! `tools/build-threat-list.sh`.

use std::io::{self, BufRead};
use std::process::ExitCode;

use condor_adapters::file_list_store::FileListStore;
use condor_domain::{Domain, DomainHash, ListSnapshot, ThreatList};
use condor_engine::ListStore;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (Some(path), Some(Ok(version)), Some(Ok(published_at))) = (
        args.next(),
        args.next().map(|v| v.parse()),
        args.next().map(|v| v.parse()),
    ) else {
        eprintln!("usage: threat_list <output> <version> <published> < domains");
        return ExitCode::FAILURE;
    };
    let mut blocked = Vec::new();
    for line in io::stdin().lock().lines() {
        // A domain left out in silence would look protected and not be.
        let Some(domain) = line.ok().and_then(|line| Domain::parse(line.trim()).ok()) else {
            eprintln!("a line is not a domain");
            return ExitCode::FAILURE;
        };
        blocked.push(DomainHash::from(&domain));
    }
    let snapshot = ListSnapshot {
        version,
        published_at,
        list: ThreatList::new(blocked, vec![]),
    };
    if FileListStore::new(path).save(&snapshot).is_err() {
        eprintln!("could not write the list");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
