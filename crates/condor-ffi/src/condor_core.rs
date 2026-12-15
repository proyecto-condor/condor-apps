use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use condor_adapters::file_candidate_queue::FileCandidateQueue;
use condor_adapters::file_list_source::FileListSource;
use condor_adapters::file_list_store::FileListStore;
use condor_adapters::file_seen_store::FileSeenStore;
#[cfg(feature = "http")]
use condor_adapters::http_candidate_sink::HttpCandidateSink;
use condor_adapters::local_candidate_sink::LocalCandidateSink;
use condor_adapters::local_signal_sink::LocalSignalSink;
use condor_adapters::system_clock::SystemClock;
use condor_engine::{
    Candidate, CandidateSink, CandidateSource, POPULAR_HEADER, PopularDomains, SubmitError,
};

use crate::contribution::Contribution;
use crate::filter::{self, Filter};
use crate::uploader::Uploader;
use crate::{CoreConfig, CoreError, DnsAction, Status, Submission};

type AppFilter = Filter<
    FileListSource,
    FileListStore,
    LocalSignalSink,
    SystemClock,
    FileCandidateQueue,
    FileSeenStore,
>;

/// The sink the build chose: `condor-backend`, or mock mode's local count.
enum AppSink {
    #[cfg(feature = "http")]
    Http(HttpCandidateSink),
    Local(LocalCandidateSink),
}

impl CandidateSink for AppSink {
    fn submit(&mut self, source: CandidateSource, batch: &[Candidate]) -> Result<u32, SubmitError> {
        match self {
            #[cfg(feature = "http")]
            Self::Http(sink) => sink.submit(source, batch),
            Self::Local(sink) => sink.submit(source, batch),
        }
    }
}

/// One per process: the tunnel's, or the app's own in mock mode.
#[derive(uniffi::Object)]
pub struct CondorCore {
    filter: Mutex<AppFilter>,
    uploader: Mutex<Uploader<FileCandidateQueue, AppSink>>,
    popular_path: PathBuf,
}

#[uniffi::export]
impl CondorCore {
    /// Builds the core. It allows everything until the first `sync_now` loads a list.
    #[uniffi::constructor]
    pub fn start(config: CoreConfig) -> Result<Arc<Self>, CoreError> {
        if [
            &config.list_path,
            &config.source_path,
            &config.shared_folder,
            &config.popular_path,
        ]
        .iter()
        .any(|path| path.is_empty())
        {
            return Err(CoreError::InvalidConfig);
        }
        let folder = Path::new(&config.shared_folder);
        let contribution = Contribution::off(
            FileCandidateQueue::new(folder),
            FileSeenStore::new(seen_path(folder)),
        );
        let filter = Filter::new(
            FileListSource::new(config.source_path),
            FileListStore::new(config.list_path),
            LocalSignalSink::default(),
            SystemClock,
            contribution,
            config.resolver,
            config.utc_offset_seconds,
        );
        let sink = match config.submission {
            #[cfg(feature = "http")]
            Submission::Http { base_url } => Some(AppSink::Http(HttpCandidateSink::new(&base_url))),
            #[cfg(not(feature = "http"))]
            Submission::Http { .. } => return Err(CoreError::InvalidConfig),
            Submission::Local => Some(AppSink::Local(LocalCandidateSink::default())),
            Submission::Off => None,
        };
        let core = Arc::new(Self {
            filter: Mutex::new(filter),
            uploader: Mutex::new(Uploader {
                queue: FileCandidateQueue::new(folder),
                sink,
                sent: 0,
            }),
            popular_path: PathBuf::from(config.popular_path),
        });
        core.set_contribution(config.contribute_browsing)?;
        Ok(core)
    }

    pub fn handle_dns_packet(&self, packet: Vec<u8>) -> DnsAction {
        self.filter().handle(&packet)
    }

    /// `None` when `query_packet` is not a datagram the tunnel read: drop the answer.
    pub fn relay_answer(&self, query_packet: Vec<u8>, answer: Vec<u8>) -> Option<Vec<u8>> {
        filter::relay(&query_packet, &answer)
    }

    /// Loads the kept list, fetches a newer one, delivers signals and, with the person's
    /// opt-in, sends the waiting candidates. An error is for the log only: filtering goes on
    /// with the best list available. Call it off the packet path: sending may take seconds.
    pub fn sync_now(&self) -> Result<(), CoreError> {
        let (synced, contributing) = {
            let mut filter = self.filter();
            (filter.sync(), filter.contribution.is_on())
        };
        let submitted = self.uploader().submit(contributing, &SystemClock);
        synced?;
        submitted
    }

    /// The person turned "Enviar sitios nuevos para revisión" on or off. Off deletes what
    /// waits and the record of what was sent.
    pub fn set_contribution(&self, browsing: bool) -> Result<(), CoreError> {
        let popular = if browsing {
            Some(load_popular(&self.popular_path)?)
        } else {
            None
        };
        self.filter().contribution.set(popular)
    }

    pub fn status(&self) -> Status {
        let mut status = self.filter().status();
        status.candidates_sent = self.uploader().sent;
        status
    }

    /// The blocked site to notify the person about now, defanged: at most once per site every
    /// ten minutes and one every thirty seconds (the latest wins). `None` most of the time.
    pub fn take_block_notice(&self) -> Option<String> {
        self.filter().take_block_notice()
    }

    /// From now on every query is forwarded untouched; pending signals get a last try.
    pub fn stop(&self) -> Result<(), CoreError> {
        self.filter().stop()
    }
}

/// The app turned contribution off while no core was running: deletes what waits in
/// `shared_folder` and the record of what was sent.
#[uniffi::export]
pub fn forget_browsing_contribution(shared_folder: String) -> Result<(), CoreError> {
    let folder = Path::new(&shared_folder);
    let mut contribution = Contribution::off(
        FileCandidateQueue::new(folder),
        FileSeenStore::new(seen_path(folder)),
    );
    contribution.set(None)
}

impl CondorCore {
    /// A panic elsewhere cannot leave the filter half-updated, so a poisoned lock is reused
    /// rather than leaving the user without DNS (CO-6).
    fn filter(&self) -> MutexGuard<'_, AppFilter> {
        self.filter.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn uploader(&self) -> MutexGuard<'_, Uploader<FileCandidateQueue, AppSink>> {
        self.uploader.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn seen_path(folder: &Path) -> PathBuf {
    folder.join("seen-domains")
}

/// Streams the file so its 4 MB are held once, not twice: the tunnel's memory is tight.
fn load_popular(path: &Path) -> Result<PopularDomains, CoreError> {
    read_prefixes(path)
        .ok()
        .and_then(PopularDomains::from_prefixes)
        .ok_or(CoreError::PopularDomainsUnreadable)
}

fn read_prefixes(path: &Path) -> std::io::Result<Vec<u32>> {
    let file = File::open(path)?;
    let body_len = file
        .metadata()?
        .len()
        .saturating_sub(POPULAR_HEADER.len() as u64);
    let mut reader = BufReader::new(file);
    let mut header = [0; POPULAR_HEADER.len()];
    reader.read_exact(&mut header)?;
    if header != POPULAR_HEADER || body_len % 4 != 0 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut prefixes = Vec::with_capacity(usize::try_from(body_len / 4).unwrap_or(0));
    let mut word = [0; 4];
    while reader.read_exact(&mut word).is_ok() {
        prefixes.push(u32::from_be_bytes(word));
    }
    Ok(prefixes)
}
