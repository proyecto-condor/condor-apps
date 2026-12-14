use condor_engine::{ListSnapshot, ListStore, StoreError};

/// Keeps the list in memory. `broken` makes every call fail.
#[derive(Debug, Clone, Default)]
pub struct MemoryListStore {
    pub stored: Option<ListSnapshot>,
    pub broken: bool,
}

impl ListStore for MemoryListStore {
    fn load(&self) -> Result<Option<ListSnapshot>, StoreError> {
        if self.broken {
            return Err(StoreError::Unreadable);
        }
        Ok(self.stored.clone())
    }

    fn save(&mut self, snapshot: &ListSnapshot) -> Result<(), StoreError> {
        if self.broken {
            return Err(StoreError::Unwritable);
        }
        self.stored = Some(snapshot.clone());
        Ok(())
    }
}
