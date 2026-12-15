use condor_engine::{QueueError, SeenDomains, SeenStore};

/// Keeps the seen domains in memory.
#[derive(Debug, Clone, Default)]
pub struct MemorySeenStore {
    pub stored: Option<SeenDomains>,
}

impl SeenStore for MemorySeenStore {
    fn load(&self) -> Result<SeenDomains, QueueError> {
        Ok(self
            .stored
            .clone()
            .unwrap_or_else(|| SeenDomains::new(super::CAPACITY)))
    }

    fn save(&mut self, seen: &SeenDomains) -> Result<(), QueueError> {
        self.stored = Some(seen.clone());
        Ok(())
    }

    fn clear(&mut self) -> Result<(), QueueError> {
        self.stored = None;
        Ok(())
    }
}
