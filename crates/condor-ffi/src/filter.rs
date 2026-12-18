use std::net::{IpAddr, Ipv4Addr};

use condor_dns::Query;
use condor_engine::{
    BlockNotices, CandidateQueue, Clock, DailyBlocks, Domain, ListSnapshot, ListSource, ListStore,
    RecentBlocks, SeenStore, SignalBuffer, SignalSink, Verdict, check_domain, defang,
    flush_signals, record_block, sync_list,
};

use crate::contribution::Contribution;
use crate::datagram::Datagram;
use crate::{CoreError, Resolver};

/// Enough for a week of heavy blocking offline; the oldest signal goes first.
const SIGNAL_CAPACITY: usize = 1_024;
/// The largest answer `condor-dns` writes.
const ANSWER_CAPACITY: usize = 512;
/// RFC 5737 documentation address: what the fake resolver answers in mock mode.
const FAKE_ADDRESS: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));
const FAKE_TTL_SECONDS: u32 = 60;

/// What the native layer does with one packet read from the tunnel.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum DnsAction {
    /// Write `packet` back into the tunnel: the answer is ready.
    Reply { packet: Vec<u8> },
    /// Send `query` to the network's DNS and hand its answer to `relay_answer`.
    Forward { query: Vec<u8> },
    /// Not a UDP datagram, so not DNS: there is nothing to forward.
    Ignore,
}

/// What the single screen shows.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Status {
    pub list_version: Option<u64>,
    /// Unix seconds of the last time the list was checked successfully.
    pub last_sync_at: Option<u64>,
    pub blocked_today: u32,
    /// Candidates the server accepted since this core started (ADR 0010).
    pub candidates_sent: u32,
    /// Today's blocked sites, newest first. Kept in memory only, never sent.
    pub recent_blocks: Vec<BlockedSite>,
}

/// A site blocked today, as the person sees it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BlockedSite {
    /// The name that was asked for, defanged: `login[.]pagos-banco[.]test`.
    pub site: String,
    /// Unix seconds.
    pub at: u64,
}

/// The filter with its ports. Generic so tests run it with the adapters' fakes.
pub(crate) struct Filter<S, T, K, C, Q, Z> {
    pub(crate) source: S,
    pub(crate) store: T,
    pub(crate) sink: K,
    pub(crate) clock: C,
    pub(crate) contribution: Contribution<Q, Z>,
    resolver: Resolver,
    utc_offset_seconds: i64,
    list: Option<ListSnapshot>,
    last_sync_at: Option<u64>,
    signals: SignalBuffer,
    blocked: DailyBlocks,
    recent: RecentBlocks,
    notices: BlockNotices,
    stopped: bool,
}

impl<S, T, K, C, Q, Z> Filter<S, T, K, C, Q, Z>
where
    S: ListSource,
    T: ListStore,
    K: SignalSink,
    C: Clock,
    Q: CandidateQueue,
    Z: SeenStore,
{
    pub(crate) fn new(
        source: S,
        store: T,
        sink: K,
        clock: C,
        contribution: Contribution<Q, Z>,
        resolver: Resolver,
        utc_offset_seconds: i32,
    ) -> Self {
        Self {
            source,
            store,
            sink,
            clock,
            contribution,
            resolver,
            utc_offset_seconds: i64::from(utc_offset_seconds),
            list: None,
            last_sync_at: None,
            signals: SignalBuffer::new(SIGNAL_CAPACITY),
            blocked: DailyBlocks::default(),
            recent: RecentBlocks::default(),
            notices: BlockNotices::default(),
            stopped: false,
        }
    }

    /// Picks up the list kept from the last run if none is in use, fetches a newer one and
    /// delivers pending signals. Every step runs even if an earlier one failed; the first
    /// failure is returned for the native layer to log, and filtering goes on with the best
    /// list available (CO-4, CO-6).
    pub(crate) fn sync(&mut self) -> Result<(), CoreError> {
        let loaded = match self.list {
            Some(_) => Ok(()),
            None => self.store.load().map(|stored| self.list = stored),
        };
        let current = self.list.as_ref().map(|snapshot| snapshot.version);
        let synced = sync_list(current, &mut self.source, &mut self.store).map(|newer| {
            self.last_sync_at = Some(self.clock.unix_seconds());
            if let Some(newer) = newer {
                self.list = Some(newer);
            }
        });
        let flushed = flush_signals(&mut self.signals, &mut self.sink);
        let contributed = self.contribution.take_failure();
        loaded?;
        synced?;
        flushed?;
        contributed
    }

    pub(crate) fn stop(&mut self) -> Result<(), CoreError> {
        self.stopped = true;
        flush_signals(&mut self.signals, &mut self.sink)?;
        Ok(())
    }

    /// The hot path. Anything it cannot read is forwarded untouched (CO-6).
    pub(crate) fn handle(&mut self, packet: &[u8]) -> DnsAction {
        let Some(datagram) = Datagram::parse(packet) else {
            return DnsAction::Ignore;
        };
        let forward = || DnsAction::Forward {
            query: datagram.payload().to_vec(),
        };
        let (Ok(query), Some(snapshot), false) = (
            Query::parse(datagram.payload()),
            self.list.as_ref(),
            self.stopped,
        ) else {
            return forward();
        };

        let mut answer = [0; ANSWER_CAPACITY];
        let written = match check_domain(&snapshot.list, query.name()) {
            Verdict::Block { listed } => {
                record_block(&mut self.signals, &self.clock, listed);
                if let Ok(site) = Domain::parse(query.name()) {
                    self.notices.record(&site, self.clock.unix_seconds());
                    if self.recent.record(site, self.local_seconds()) {
                        self.blocked.record(self.local_seconds());
                    }
                }
                query.write_nxdomain(&mut answer)
            }
            Verdict::Allow => {
                self.contribution.visit(query.name(), &self.clock);
                match self.resolver {
                    Resolver::Upstream => return forward(),
                    Resolver::Fake => {
                        query.write_address(FAKE_ADDRESS, FAKE_TTL_SECONDS, &mut answer)
                    }
                }
            }
        };
        written
            .ok()
            .and_then(|len| answer.get(..len))
            .and_then(|answer| datagram.reply(answer))
            .map_or_else(forward, |packet| DnsAction::Reply { packet })
    }

    pub(crate) fn status(&self) -> Status {
        Status {
            list_version: self.list.as_ref().map(|snapshot| snapshot.version),
            last_sync_at: self.last_sync_at,
            blocked_today: self.blocked.today(self.local_seconds()),
            candidates_sent: 0,
            recent_blocks: self
                .recent
                .today(self.local_seconds())
                .map(|(site, local)| BlockedSite {
                    site: defang(site),
                    at: u64::try_from(local.saturating_sub(self.utc_offset_seconds)).unwrap_or(0),
                })
                .collect(),
        }
    }

    /// The blocked site to tell the person about now, defanged, if any (throttled).
    pub(crate) fn take_block_notice(&mut self) -> Option<String> {
        self.notices
            .take(self.clock.unix_seconds())
            .map(|site| defang(&site))
    }

    fn local_seconds(&self) -> i64 {
        i64::try_from(self.clock.unix_seconds())
            .unwrap_or(i64::MAX)
            .saturating_add(self.utc_offset_seconds)
    }
}

/// Wraps an upstream answer to go back to whoever sent the query.
pub(crate) fn relay(query_packet: &[u8], answer: &[u8]) -> Option<Vec<u8>> {
    Datagram::parse(query_packet)?.reply(answer)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use condor_adapters::file_candidate_queue::fake::BrokenCandidateQueue;
    use condor_adapters::file_list_source::fake::FixedListSource;
    use condor_adapters::file_list_store::fake::MemoryListStore;
    use condor_adapters::file_seen_store::fake::MemorySeenStore;
    use condor_adapters::local_signal_sink::LocalSignalSink;
    use condor_adapters::local_signal_sink::fake::OfflineSignalSink;
    use condor_adapters::system_clock::fake::FixedClock;
    use condor_engine::{
        Candidate, CandidateSource, Domain, DomainHash, PopularDomains, QueueError, SignalSink,
        SourceError, ThreatList,
    };

    use super::*;
    use crate::datagram::tests::udp_v4;

    /// 2026-12-13 12:00 UTC.
    const NOW: u64 = 1_797_163_200;
    const BOGOTA: i32 = -5 * 3_600;
    const A: u16 = 1;

    fn list(version: u64) -> ListSnapshot {
        ListSnapshot {
            version,
            published_at: NOW,
            list: ThreatList::new(vec![listed()], vec![]),
        }
    }

    /// The hash of `pagos-banco.test`, as in `tests/fixtures/lists/test-list.txt`.
    fn listed() -> DomainHash {
        DomainHash(0x9794_0318_4513_4fdb)
    }

    fn dns_query(name: &str, qtype: u16) -> Vec<u8> {
        let mut packet = vec![0x12, 0x34, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
        for label in name.split('.') {
            packet.push(label.len() as u8);
            packet.extend_from_slice(label.as_bytes());
        }
        packet.push(0);
        packet.extend_from_slice(&qtype.to_be_bytes());
        packet.extend_from_slice(&1u16.to_be_bytes());
        packet
    }

    fn packet(name: &str) -> Vec<u8> {
        udp_v4(&dns_query(name, A))
    }

    /// Candidates in memory, for the filter's own tests.
    #[derive(Default)]
    struct Queue(Vec<Candidate>);

    impl CandidateQueue for Queue {
        fn push(&mut self, _: CandidateSource, candidate: &Candidate) -> Result<(), QueueError> {
            self.0.push(candidate.clone());
            Ok(())
        }
        fn pending(&self, _: CandidateSource, max: usize) -> Result<Vec<Candidate>, QueueError> {
            Ok(self.0.iter().take(max).cloned().collect())
        }
        fn remove(&mut self, _: CandidateSource, sent: &[Candidate]) -> Result<(), QueueError> {
            self.0.retain(|candidate| !sent.contains(candidate));
            Ok(())
        }
        fn clear(&mut self, _: CandidateSource) -> Result<(), QueueError> {
            self.0.clear();
            Ok(())
        }
    }

    fn off() -> Contribution<Queue, MemorySeenStore> {
        Contribution::off(Queue::default(), MemorySeenStore::default())
    }

    fn popular() -> PopularDomains {
        PopularDomains::new(&[Domain::parse("example.com").unwrap()])
    }

    type TestFilter<K, Q = Queue> =
        Filter<FixedListSource, MemoryListStore, K, FixedClock, Q, MemorySeenStore>;

    fn filter_with<K: SignalSink>(sink: K, resolver: Resolver) -> TestFilter<K> {
        let mut filter = Filter::new(
            FixedListSource(Ok(list(1))),
            MemoryListStore::default(),
            sink,
            FixedClock(NOW),
            off(),
            resolver,
            BOGOTA,
        );
        filter.sync().unwrap();
        filter
    }

    fn filter() -> TestFilter<LocalSignalSink> {
        filter_with(LocalSignalSink::default(), Resolver::Upstream)
    }

    fn rcode(action: &DnsAction) -> u8 {
        let DnsAction::Reply { packet } = action else {
            unreachable!("expected a reply, got {action:?}");
        };
        let answer = Datagram::parse(packet).unwrap().payload();
        answer[3] & 0x0F
    }

    #[test]
    fn answers_a_listed_name_with_nxdomain_and_counts_it() {
        let mut filter = filter();
        let action = filter.handle(&packet("login.pagos-banco.test"));
        assert_eq!(rcode(&action), 3);
        assert_eq!(filter.status().blocked_today, 1);
    }

    #[test]
    fn lists_todays_blocks_defanged_and_announces_them_once() {
        let mut filter = filter();
        filter.handle(&packet("login.pagos-banco.test"));
        filter.handle(&packet("example.com"));
        assert_eq!(
            filter.status().recent_blocks,
            [BlockedSite {
                site: String::from("login[.]pagos-banco[.]test"),
                at: NOW
            }]
        );
        assert_eq!(
            filter.take_block_notice().as_deref(),
            Some("login[.]pagos-banco[.]test")
        );
        assert_eq!(filter.take_block_notice(), None);
    }

    #[test]
    fn forwards_an_unlisted_name_untouched() {
        let mut filter = filter();
        let query = dns_query("example.com", A);
        assert_eq!(filter.handle(&udp_v4(&query)), DnsAction::Forward { query });
        assert_eq!(filter.status().blocked_today, 0);
    }

    #[test]
    fn the_fake_resolver_answers_an_unlisted_name_itself() {
        let mut filter = filter_with(LocalSignalSink::default(), Resolver::Fake);
        let action = filter.handle(&packet("example.com"));
        assert_eq!(rcode(&action), 0);
        let DnsAction::Reply { packet } = action else {
            unreachable!()
        };
        assert!(packet.ends_with(&[192, 0, 2, 1]));
    }

    #[test]
    fn forwards_a_payload_that_is_not_a_dns_query() {
        let mut filter = filter();
        assert_eq!(
            filter.handle(&udp_v4(b"not dns")),
            DnsAction::Forward {
                query: b"not dns".to_vec()
            }
        );
    }

    #[test]
    fn ignores_a_packet_that_is_not_udp() {
        assert_eq!(filter().handle(&[0x45, 0, 0]), DnsAction::Ignore);
    }

    #[test]
    fn forwards_everything_without_a_list() {
        let mut filter = Filter::new(
            FixedListSource(Err(SourceError::Unavailable)),
            MemoryListStore::default(),
            LocalSignalSink::default(),
            FixedClock(NOW),
            off(),
            Resolver::Upstream,
            0,
        );
        assert_eq!(filter.sync(), Err(CoreError::ListUnavailable));
        assert!(matches!(
            filter.handle(&packet("pagos-banco.test")),
            DnsAction::Forward { .. }
        ));
    }

    #[test]
    fn forwards_everything_once_stopped() {
        let mut filter = filter();
        filter.stop().unwrap();
        assert!(matches!(
            filter.handle(&packet("pagos-banco.test")),
            DnsAction::Forward { .. }
        ));
    }

    #[test]
    fn keeps_blocking_with_the_last_list_when_sync_fails() {
        let mut filter = filter();
        filter.source = FixedListSource(Err(SourceError::Malformed));
        assert_eq!(filter.sync(), Err(CoreError::ListMalformed));
        assert_eq!(rcode(&filter.handle(&packet("pagos-banco.test"))), 3);
        assert_eq!(filter.status().list_version, Some(1));
    }

    #[test]
    fn a_newer_list_replaces_the_one_in_use_and_is_stored() {
        let mut filter = filter();
        filter.source = FixedListSource(Ok(list(2)));
        filter.sync().unwrap();
        assert_eq!(filter.status().list_version, Some(2));
        assert_eq!(filter.store.stored.as_ref().map(|s| s.version), Some(2));
    }

    #[test]
    fn starts_with_the_stored_list() {
        let mut filter = Filter::new(
            FixedListSource(Err(SourceError::Unavailable)),
            MemoryListStore {
                stored: Some(list(7)),
                broken: false,
            },
            LocalSignalSink::default(),
            FixedClock(NOW),
            off(),
            Resolver::Upstream,
            0,
        );
        assert_eq!(filter.sync(), Err(CoreError::ListUnavailable));
        assert_eq!(filter.status().list_version, Some(7));
        assert_eq!(rcode(&filter.handle(&packet("pagos-banco.test"))), 3);
    }

    #[test]
    fn reports_a_broken_store_first() {
        let mut filter = Filter::new(
            FixedListSource(Ok(list(1))),
            MemoryListStore {
                stored: None,
                broken: true,
            },
            LocalSignalSink::default(),
            FixedClock(NOW),
            off(),
            Resolver::Upstream,
            0,
        );
        assert_eq!(filter.sync(), Err(CoreError::StoredListUnreadable));
        assert_eq!(filter.status().list_version, None);
    }

    #[test]
    fn delivers_block_signals_on_sync() {
        let mut filter = filter();
        filter.handle(&packet("pagos-banco.test"));
        filter.handle(&packet("pagos-banco.test"));
        filter.sync().unwrap();
        assert_eq!(filter.sink.kept(), 2);
    }

    #[test]
    fn an_offline_sink_is_reported_and_blocking_goes_on() {
        let mut filter = filter_with(OfflineSignalSink, Resolver::Upstream);
        filter.handle(&packet("pagos-banco.test"));
        assert_eq!(filter.sync(), Err(CoreError::SignalsNotSent));
        assert_eq!(rcode(&filter.handle(&packet("pagos-banco.test"))), 3);
        assert_eq!(filter.status().blocked_today, 1);
    }

    #[test]
    fn reports_when_the_list_was_last_checked() {
        let mut filter = filter();
        assert_eq!(filter.status().last_sync_at, Some(NOW));
        filter.clock = FixedClock(NOW + 60);
        filter.sync().unwrap();
        assert_eq!(filter.status().last_sync_at, Some(NOW + 60));
    }

    #[test]
    fn counts_today_in_local_time() {
        let mut filter = filter();
        // 04:00 UTC is still yesterday in Bogotá.
        filter.clock = FixedClock(NOW - 8 * 3_600);
        filter.handle(&packet("pagos-banco.test"));
        filter.clock = FixedClock(NOW);
        assert_eq!(filter.status().blocked_today, 0);
    }

    fn contributing() -> TestFilter<LocalSignalSink> {
        let mut filter = filter();
        filter.contribution.set(Some(popular())).unwrap();
        filter
    }

    #[test]
    fn queues_nothing_while_contribution_is_off() {
        let mut filter = filter();
        filter.handle(&packet("www.tienda-nueva.test"));
        assert!(filter.contribution.queue.0.is_empty());
    }

    #[test]
    fn queues_a_rare_allowed_domain_but_not_a_blocked_or_popular_one() {
        let mut filter = contributing();
        for name in [
            "www.tienda-nueva.test",
            "pagos-banco.test",
            "www.example.com",
            "router.local",
        ] {
            filter.handle(&packet(name));
        }
        let queued: Vec<_> = filter
            .contribution
            .queue
            .0
            .iter()
            .map(|candidate| candidate.domain.as_str())
            .collect();
        assert_eq!(queued, ["tienda-nueva.test"]);
    }

    #[test]
    fn turning_contribution_off_deletes_what_waits() {
        let mut filter = contributing();
        filter.handle(&packet("tienda-nueva.test"));
        filter.contribution.set(None).unwrap();
        assert!(filter.contribution.queue.0.is_empty());
        assert_eq!(filter.contribution.seen_store.stored, None);
        filter.handle(&packet("otra-tienda.test"));
        assert!(filter.contribution.queue.0.is_empty());
    }

    #[test]
    fn a_broken_queue_never_stops_filtering_and_is_reported_on_sync() {
        let mut filter: TestFilter<LocalSignalSink, BrokenCandidateQueue> = Filter::new(
            FixedListSource(Ok(list(1))),
            MemoryListStore::default(),
            LocalSignalSink::default(),
            FixedClock(NOW),
            Contribution::off(BrokenCandidateQueue, MemorySeenStore::default()),
            Resolver::Upstream,
            0,
        );
        filter.sync().unwrap();
        filter.contribution.set(Some(popular())).unwrap();
        assert!(matches!(
            filter.handle(&packet("tienda-nueva.test")),
            DnsAction::Forward { .. }
        ));
        assert_eq!(filter.sync(), Err(CoreError::CandidatesNotStored));
        assert_eq!(filter.sync(), Ok(()));
    }

    #[test]
    fn relays_an_upstream_answer_back_to_the_asker() {
        let query = packet("example.com");
        let reply = relay(&query, b"upstream answer").unwrap();
        assert_eq!(
            Datagram::parse(&reply).unwrap().payload(),
            b"upstream answer"
        );
        assert!(relay(b"garbage", b"answer").is_none());
    }
}
