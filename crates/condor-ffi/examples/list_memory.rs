//! Loads a synthetic list of N entries through the real core, to measure peak memory:
//!
//! ```sh
//! cargo build --release -p condor-ffi --example list_memory
//! /usr/bin/time -l target/release/examples/list_memory 1000000
//! /usr/bin/time -l target/release/examples/list_memory 1000000 contribute
//! ```
//!
//! With `contribute`, browsing contribution is on, so the popular-domains set is loaded too.

use std::error::Error;
use std::fs::File;
use std::io::{BufWriter, Write};

use condor_ffi::{CondorCore, CoreConfig, Resolver, Submission};

fn main() -> Result<(), Box<dyn Error>> {
    let entries: u64 = std::env::args()
        .nth(1)
        .map_or(Ok(1_000_000), |n| n.parse())?;
    let contribute = std::env::args().nth(2).as_deref() == Some("contribute");
    let dir = std::env::temp_dir().join(format!("condor-list-memory-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;

    // Written line by line so the measurement is the core's, not this generator's.
    let source = dir.join("source");
    let mut out = BufWriter::new(File::create(&source)?);
    writeln!(out, "condor-list 1\nversion 1\npublished 1797120000")?;
    for i in 0..entries {
        writeln!(out, "block {:016x}", i.wrapping_mul(0x9E37_79B9_7F4A_7C15))?;
    }
    out.flush()?;
    drop(out);

    let core = CondorCore::start(CoreConfig {
        list_path: dir.join("list").to_string_lossy().into_owned(),
        source_path: source.to_string_lossy().into_owned(),
        resolver: Resolver::Upstream,
        utc_offset_seconds: 0,
        shared_folder: dir.to_string_lossy().into_owned(),
        popular_path: concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/popular-domains.bin"
        )
        .to_owned(),
        submission: Submission::Off,
        contribute_browsing: contribute,
    })?;
    core.sync_now()?;
    println!(
        "{entries} entries loaded, list version {:?}",
        core.status().list_version
    );

    std::fs::remove_dir_all(&dir)?;
    Ok(())
}
