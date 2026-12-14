use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use condor_adapters::file_list_source::FileListSource;
use condor_adapters::file_list_store::FileListStore;
use condor_adapters::local_signal_sink::LocalSignalSink;
use condor_adapters::system_clock::SystemClock;

use crate::filter::{self, Filter};
use crate::{CoreConfig, CoreError, DnsAction, Status};

type AppFilter = Filter<FileListSource, FileListStore, LocalSignalSink, SystemClock>;

/// One per process: the tunnel's, or the app's own in mock mode.
#[derive(uniffi::Object)]
pub struct CondorCore {
    filter: Mutex<AppFilter>,
}

#[uniffi::export]
impl CondorCore {
    /// Builds the core. It allows everything until the first `sync_now` loads a list.
    #[uniffi::constructor]
    pub fn start(config: CoreConfig) -> Result<Arc<Self>, CoreError> {
        if config.list_path.is_empty() || config.source_path.is_empty() {
            return Err(CoreError::InvalidConfig);
        }
        let filter = Filter::new(
            FileListSource::new(config.source_path),
            FileListStore::new(config.list_path),
            LocalSignalSink::default(),
            SystemClock,
            config.resolver,
            config.utc_offset_seconds,
        );
        Ok(Arc::new(Self {
            filter: Mutex::new(filter),
        }))
    }

    pub fn handle_dns_packet(&self, packet: Vec<u8>) -> DnsAction {
        self.filter().handle(&packet)
    }

    /// `None` when `query_packet` is not a datagram the tunnel read: drop the answer.
    pub fn relay_answer(&self, query_packet: Vec<u8>, answer: Vec<u8>) -> Option<Vec<u8>> {
        filter::relay(&query_packet, &answer)
    }

    /// Loads the kept list, fetches a newer one and delivers signals. An error is for the
    /// log only: filtering goes on with the best list available.
    pub fn sync_now(&self) -> Result<(), CoreError> {
        self.filter().sync()
    }

    pub fn status(&self) -> Status {
        self.filter().status()
    }

    /// From now on every query is forwarded untouched; pending signals get a last try.
    pub fn stop(&self) -> Result<(), CoreError> {
        self.filter().stop()
    }
}

impl CondorCore {
    /// A panic elsewhere cannot leave the filter half-updated, so a poisoned lock is reused
    /// rather than leaving the user without DNS (CO-6).
    fn filter(&self) -> MutexGuard<'_, AppFilter> {
        self.filter.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
