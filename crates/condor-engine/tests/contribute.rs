#![allow(clippy::unwrap_used)]

use std::collections::HashMap;

use condor_engine::{
    BATCH_SIZE, Candidate, CandidateQueue, CandidateSink, CandidateSource, Clock, ContributeError,
    Domain, DomainHash, MessageVerdict, PopularDomains, QueueError, SeenDomains, SeenStore,
    SubmitError, ThreatList, classify_message, contribute_visit, stop_contributing,
    submit_candidates,
};

/// 2026-12-13 14:25:00 UTC.
const NOW: u64 = 1_797_171_900;
const HOUR: u64 = 1_797_170_400;

struct At(u64);

impl Clock for At {
    fn unix_seconds(&self) -> u64 {
        self.0
    }
}

#[derive(Default)]
struct Queue(HashMap<CandidateSource, Vec<Candidate>>);

impl CandidateQueue for Queue {
    fn push(&mut self, source: CandidateSource, candidate: &Candidate) -> Result<(), QueueError> {
        self.0.entry(source).or_default().push(candidate.clone());
        Ok(())
    }

    fn pending(&self, source: CandidateSource, max: usize) -> Result<Vec<Candidate>, QueueError> {
        Ok(self
            .0
            .get(&source)
            .map_or_else(Vec::new, |q| q.iter().take(max).cloned().collect()))
    }

    fn remove(&mut self, source: CandidateSource, sent: &[Candidate]) -> Result<(), QueueError> {
        if let Some(queue) = self.0.get_mut(&source) {
            queue.retain(|candidate| !sent.contains(candidate));
        }
        Ok(())
    }

    fn clear(&mut self, source: CandidateSource) -> Result<(), QueueError> {
        self.0.remove(&source);
        Ok(())
    }
}

impl Queue {
    fn len(&self, source: CandidateSource) -> usize {
        self.0.get(&source).map_or(0, Vec::len)
    }
}

#[derive(Default)]
struct Seen(Option<Vec<DomainHash>>);

impl SeenStore for Seen {
    fn load(&self) -> Result<SeenDomains, QueueError> {
        Ok(SeenDomains::from_hashes(
            8,
            self.0.clone().unwrap_or_default(),
        ))
    }

    fn save(&mut self, seen: &SeenDomains) -> Result<(), QueueError> {
        self.0 = Some(seen.hashes().collect());
        Ok(())
    }

    fn clear(&mut self) -> Result<(), QueueError> {
        self.0 = None;
        Ok(())
    }
}

/// Answers each batch with the next scripted result.
struct Sink {
    answers: Vec<Result<u32, SubmitError>>,
    batches: Vec<usize>,
}

impl CandidateSink for Sink {
    fn submit(&mut self, _: CandidateSource, batch: &[Candidate]) -> Result<u32, SubmitError> {
        self.batches.push(batch.len());
        if self.answers.is_empty() {
            return Ok(batch.len() as u32);
        }
        self.answers.remove(0)
    }
}

fn domain(name: &str) -> Domain {
    Domain::parse(name).unwrap()
}

fn popular() -> PopularDomains {
    PopularDomains::new(&[domain("google.com")])
}

fn queued(count: usize) -> Queue {
    let mut queue = Queue::default();
    for i in 0..count {
        let candidate = Candidate::new(domain(&format!("sitio-{i}.test")), None, NOW);
        queue.push(CandidateSource::Browsing, &candidate).unwrap();
    }
    queue
}

#[test]
fn queues_a_rare_domain_once_with_its_hour() {
    let (mut queue, mut store) = (Queue::default(), Seen::default());
    let mut seen = store.load().unwrap();
    for name in [
        "www.tienda-nueva.test",
        "cdn.tienda-nueva.test",
        "mail.google.com",
    ] {
        contribute_visit(
            &domain(name),
            &popular(),
            &mut seen,
            &mut queue,
            &mut store,
            &At(NOW),
        )
        .unwrap();
    }
    assert_eq!(
        queue.pending(CandidateSource::Browsing, 10).unwrap(),
        [Candidate {
            domain: domain("tienda-nueva.test"),
            url: None,
            hour: HOUR,
        }]
    );
    assert_eq!(store.load().unwrap().len(), 1, "remembered between runs");
}

#[test]
fn stopping_drops_the_queue_and_what_was_seen() {
    let (mut queue, mut store) = (Queue::default(), Seen::default());
    let mut seen = store.load().unwrap();
    contribute_visit(
        &domain("tienda-nueva.test"),
        &popular(),
        &mut seen,
        &mut queue,
        &mut store,
        &At(NOW),
    )
    .unwrap();
    stop_contributing(&mut queue, &mut seen, &mut store).unwrap();
    assert_eq!(queue.len(CandidateSource::Browsing), 0);
    assert!(seen.is_empty());
    assert_eq!(store.0, None);
}

#[test]
fn sends_in_batches_of_fifty_and_empties_the_queue() {
    let mut queue = queued(120);
    let mut sink = Sink {
        answers: vec![],
        batches: vec![],
    };
    let accepted =
        submit_candidates(CandidateSource::Browsing, &mut queue, &mut sink, &At(NOW)).unwrap();
    assert_eq!(accepted, 120);
    assert_eq!(sink.batches, [BATCH_SIZE, BATCH_SIZE, 20]);
    assert_eq!(queue.len(CandidateSource::Browsing), 0);
}

#[test]
fn drops_a_rejected_batch_and_goes_on() {
    let mut queue = queued(60);
    let mut sink = Sink {
        answers: vec![Err(SubmitError::Rejected)],
        batches: vec![],
    };
    let accepted =
        submit_candidates(CandidateSource::Browsing, &mut queue, &mut sink, &At(NOW)).unwrap();
    assert_eq!(accepted, 10);
    assert_eq!(queue.len(CandidateSource::Browsing), 0);
}

#[test]
fn keeps_the_batch_when_the_server_is_unavailable() {
    let mut queue = queued(60);
    let mut sink = Sink {
        answers: vec![Ok(50), Err(SubmitError::Unavailable)],
        batches: vec![],
    };
    assert_eq!(
        submit_candidates(CandidateSource::Browsing, &mut queue, &mut sink, &At(NOW)),
        Err(ContributeError::Submit(SubmitError::Unavailable))
    );
    assert_eq!(queue.len(CandidateSource::Browsing), 10);
}

#[test]
fn sends_only_the_asked_source() {
    let mut queue = queued(3);
    let mut sink = Sink {
        answers: vec![],
        batches: vec![],
    };
    assert_eq!(
        submit_candidates(CandidateSource::Sms, &mut queue, &mut sink, &At(NOW)),
        Ok(0)
    );
    assert!(sink.batches.is_empty());
    assert_eq!(queue.len(CandidateSource::Browsing), 3);
}

#[test]
fn drops_candidates_too_old_to_be_accepted_without_sending_them() {
    let mut queue = queued(2);
    let fresh = Candidate::new(domain("reciente.test"), None, NOW + 8 * 24 * 3_600);
    queue.push(CandidateSource::Browsing, &fresh).unwrap();
    let mut sink = Sink {
        answers: vec![],
        batches: vec![],
    };
    let later = At(NOW + 8 * 24 * 3_600);
    assert_eq!(
        submit_candidates(CandidateSource::Browsing, &mut queue, &mut sink, &later),
        Ok(1)
    );
    assert_eq!(sink.batches, [1]);
    assert_eq!(queue.len(CandidateSource::Browsing), 0);
}

#[test]
fn a_message_with_a_listed_link_is_junk() {
    let list = ThreatList::new(vec![DomainHash::from(&domain("pagos-banco.test"))], vec![]);
    assert_eq!(
        classify_message(
            &list,
            "Su clave vence hoy: hxxps://login.pagos-banco[.]test/x"
        ),
        MessageVerdict::Junk
    );
    assert_eq!(
        classify_message(&list, "Su pedido llega mañana: https://example.com/p"),
        MessageVerdict::Allow
    );
    assert_eq!(
        classify_message(&list, "Hola, nos vemos a las 3"),
        MessageVerdict::Allow
    );
}
