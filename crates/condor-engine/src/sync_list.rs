use condor_domain::ListSnapshot;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SourceError {
    #[error("the list could not be fetched")]
    Unavailable,
    #[error("the fetched list cannot be read")]
    Malformed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum StoreError {
    #[error("the stored list cannot be read")]
    Unreadable,
    #[error("the list could not be stored")]
    Unwritable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SyncError {
    #[error(transparent)]
    Source(#[from] SourceError),
    #[error(transparent)]
    Store(#[from] StoreError),
}

/// Where the latest published list comes from.
pub trait ListSource {
    fn fetch(&mut self) -> Result<ListSnapshot, SourceError>;
}

/// Where the list in use is kept between runs.
pub trait ListStore {
    fn load(&self) -> Result<Option<ListSnapshot>, StoreError>;
    fn save(&mut self, snapshot: &ListSnapshot) -> Result<(), StoreError>;
}

/// Fetches the latest list and stores it when it replaces the current one.
/// Returns the list to use from now on, or `None` to keep the current one. On any error the
/// caller keeps its list (CO-4).
pub fn sync_list(
    current_version: Option<u64>,
    source: &mut impl ListSource,
    store: &mut impl ListStore,
) -> Result<Option<ListSnapshot>, SyncError> {
    let fetched = source.fetch()?;
    if !fetched.replaces(current_version) {
        return Ok(None);
    }
    store.save(&fetched)?;
    Ok(Some(fetched))
}
