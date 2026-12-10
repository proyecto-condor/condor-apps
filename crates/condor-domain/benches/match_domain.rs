use std::hint::black_box;

use condor_domain::{Domain, DomainHash, ThreatList, match_domain};
use criterion::{Criterion, criterion_group, criterion_main};

const LIST_SIZE: u64 = 500_000;

fn bench_match_domain(c: &mut Criterion) {
    // Spread pseudo-random hashes so the binary search walks a realistic depth.
    let blocked = (0..LIST_SIZE)
        .map(|i| DomainHash(i.wrapping_mul(0x9E37_79B9_7F4A_7C15)))
        .collect();
    let list = ThreatList::new(blocked, vec![]);
    let Ok(domain) = Domain::parse("login.pagos.acueducto-falso.com.co") else {
        return;
    };

    c.bench_function("match_domain_500k", |b| {
        b.iter(|| match_domain(black_box(&list), black_box(&domain)))
    });
}

criterion_group!(benches, bench_match_domain);
criterion_main!(benches);
