#![allow(clippy::unwrap_used)]

use condor_domain::Domain;
use condor_engine::{
    BlockSignal, Clock, DomainHash, SignalBuffer, SignalSink, SinkError, ThreatList, Verdict,
    check_domain, flush_signals, record_block,
};

struct At(u64);

impl Clock for At {
    fn unix_seconds(&self) -> u64 {
        self.0
    }
}

#[derive(Default)]
struct Sink {
    offline: bool,
    batches: Vec<Vec<BlockSignal>>,
}

impl SignalSink for Sink {
    fn send(&mut self, signals: &[BlockSignal]) -> Result<(), SinkError> {
        if self.offline {
            return Err(SinkError::Unavailable);
        }
        self.batches.push(signals.to_vec());
        Ok(())
    }
}

fn hash(name: &str) -> DomainHash {
    DomainHash::from(&Domain::parse(name).unwrap())
}

fn signal(entry: u64, hour: u64) -> BlockSignal {
    BlockSignal {
        hash: DomainHash(entry),
        hour,
    }
}

#[test]
fn blocks_a_listed_name_and_names_the_listed_entry() {
    let list = ThreatList::new(vec![hash("falso.test")], vec![]);
    assert_eq!(
        check_domain(&list, "Login.FALSO.test."),
        Verdict::Block {
            listed: hash("falso.test")
        }
    );
    assert_eq!(check_domain(&list, "example.com"), Verdict::Allow);
}

#[test]
fn allows_a_name_it_cannot_read() {
    let list = ThreatList::new(vec![hash("falso.test")], vec![]);
    for name in ["", ".", "fal so.test", "falso..test"] {
        assert_eq!(check_domain(&list, name), Verdict::Allow, "{name:?}");
    }
}

#[test]
fn sends_the_recorded_blocks_in_one_batch_and_only_once() {
    let mut buffer = SignalBuffer::new(8);
    let mut sink = Sink::default();
    record_block(&mut buffer, &At(3700), DomainHash(1));
    record_block(&mut buffer, &At(7300), DomainHash(2));

    assert_eq!(flush_signals(&mut buffer, &mut sink), Ok(()));
    assert_eq!(flush_signals(&mut buffer, &mut sink), Ok(()));

    assert_eq!(sink.batches, [vec![signal(1, 3600), signal(2, 7200)]]);
}

#[test]
fn keeps_the_signals_when_sending_fails() {
    let mut buffer = SignalBuffer::new(8);
    let mut sink = Sink {
        offline: true,
        ..Sink::default()
    };
    record_block(&mut buffer, &At(0), DomainHash(1));
    assert_eq!(
        flush_signals(&mut buffer, &mut sink),
        Err(SinkError::Unavailable)
    );

    sink.offline = false;
    assert_eq!(flush_signals(&mut buffer, &mut sink), Ok(()));
    assert_eq!(sink.batches, [vec![signal(1, 0)]]);
}

#[test]
fn drops_the_oldest_signals_when_full() {
    let mut buffer = SignalBuffer::new(2);
    let mut sink = Sink::default();
    for entry in 1..=3 {
        record_block(&mut buffer, &At(0), DomainHash(entry));
    }
    assert_eq!(buffer.len(), 2);

    assert_eq!(flush_signals(&mut buffer, &mut sink), Ok(()));
    assert_eq!(sink.batches, [vec![signal(2, 0), signal(3, 0)]]);
}
