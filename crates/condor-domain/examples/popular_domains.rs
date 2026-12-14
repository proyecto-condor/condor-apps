//! Builds the popular-domains file from a ranked list of domains, one per line on stdin, most
//! popular first. Each is reduced to its registrable domain by the same Public Suffix List the
//! phone uses. Writes the file to stdout. Run by `tools/build-popular-domains.sh`.

use std::collections::HashSet;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use condor_domain::{Domain, PopularDomains};

fn main() -> ExitCode {
    let mut seen = HashSet::new();
    let mut domains = Vec::new();
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else {
            eprintln!("stdin is not text");
            return ExitCode::FAILURE;
        };
        let Some(registrable) = Domain::parse(line.trim())
            .ok()
            .and_then(|d| d.registrable())
        else {
            continue;
        };
        if seen.insert(registrable.as_str().to_owned()) {
            domains.push(registrable);
        }
    }
    let popular = PopularDomains::new(&domains);
    eprintln!(
        "{} registrable domains, {} distinct prefixes",
        domains.len(),
        popular.len()
    );
    if io::stdout().lock().write_all(&popular.encode()).is_err() {
        eprintln!("could not write the file");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
