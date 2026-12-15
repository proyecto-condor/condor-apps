use condor_engine::{
    DomainHash, ListSnapshot, ListSource, ListStore, SourceError, StoreError, SyncError,
    ThreatList, sync_list,
};

struct Source(Result<ListSnapshot, SourceError>);

impl ListSource for Source {
    fn fetch(&mut self) -> Result<ListSnapshot, SourceError> {
        self.0.clone()
    }
}

#[derive(Default)]
struct Store {
    full: bool,
    saved: Vec<u64>,
}

impl ListStore for Store {
    fn load(&self) -> Result<Option<ListSnapshot>, StoreError> {
        Ok(None)
    }

    fn save(&mut self, snapshot: &ListSnapshot) -> Result<(), StoreError> {
        if self.full {
            return Err(StoreError::Unwritable);
        }
        self.saved.push(snapshot.version);
        Ok(())
    }
}

fn version(version: u64) -> ListSnapshot {
    ListSnapshot {
        version,
        published_at: 1_765_584_000,
        list: ThreatList::new(vec![DomainHash(version)], vec![]),
    }
}

#[test]
fn stores_and_returns_a_newer_list() {
    let mut store = Store::default();
    let synced = sync_list(Some(1), &mut Source(Ok(version(2))), &mut store);
    assert_eq!(synced, Ok(Some(version(2))));
    assert_eq!(store.saved, [2]);
}

#[test]
fn keeps_the_current_list_when_nothing_is_newer() {
    let mut store = Store::default();
    let synced = sync_list(Some(2), &mut Source(Ok(version(2))), &mut store);
    assert_eq!(synced, Ok(None));
    assert!(store.saved.is_empty());
}

#[test]
fn takes_any_list_when_there_is_none() {
    let mut store = Store::default();
    let synced = sync_list(None, &mut Source(Ok(version(1))), &mut store);
    assert_eq!(synced, Ok(Some(version(1))));
}

#[test]
fn reports_a_failed_fetch_and_stores_nothing() {
    let mut store = Store::default();
    let synced = sync_list(
        Some(1),
        &mut Source(Err(SourceError::Unavailable)),
        &mut store,
    );
    assert_eq!(synced, Err(SyncError::Source(SourceError::Unavailable)));
    assert!(store.saved.is_empty());
}

#[test]
fn does_not_hand_back_a_list_it_could_not_store() {
    let mut store = Store {
        full: true,
        ..Store::default()
    };
    let synced = sync_list(Some(1), &mut Source(Ok(version(2))), &mut store);
    assert_eq!(synced, Err(SyncError::Store(StoreError::Unwritable)));
}
