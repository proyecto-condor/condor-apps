use condor_engine::{ContributeError, QueueError, SinkError, SourceError, StoreError, SyncError};

/// Every failure is "allow and log": the native layer logs the variant and keeps filtering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error, uniffi::Error)]
pub enum CoreError {
    #[error("No verified threat list is available")]
    NoVerifiedList,
    #[error("The core is unavailable")]
    Unavailable,
    #[error("the configuration is missing a path")]
    InvalidConfig,
    #[error("the published list could not be fetched")]
    ListUnavailable,
    #[error("the published list cannot be read")]
    ListMalformed,
    #[error("the stored list cannot be read")]
    StoredListUnreadable,
    #[error("the list could not be stored")]
    ListNotStored,
    #[error("the signals could not be delivered")]
    SignalsNotSent,
    #[error("the popular-domains file cannot be read")]
    PopularDomainsUnreadable,
    #[error("the waiting candidates could not be read or stored")]
    CandidatesNotStored,
    #[error("the candidates could not be delivered")]
    CandidatesNotSent,
}

impl From<SyncError> for CoreError {
    fn from(error: SyncError) -> Self {
        match error {
            SyncError::Source(SourceError::Unavailable) => Self::ListUnavailable,
            SyncError::Source(SourceError::Malformed) => Self::ListMalformed,
            SyncError::Store(error) => error.into(),
        }
    }
}

impl From<StoreError> for CoreError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Unreadable => Self::StoredListUnreadable,
            StoreError::Unwritable => Self::ListNotStored,
        }
    }
}

impl From<SinkError> for CoreError {
    fn from(SinkError::Unavailable: SinkError) -> Self {
        Self::SignalsNotSent
    }
}

impl From<QueueError> for CoreError {
    fn from(_: QueueError) -> Self {
        Self::CandidatesNotStored
    }
}

impl From<ContributeError> for CoreError {
    fn from(error: ContributeError) -> Self {
        match error {
            ContributeError::Queue(_) => Self::CandidatesNotStored,
            ContributeError::Submit(_) => Self::CandidatesNotSent,
        }
    }
}
