use condor_engine::{ListSnapshot, ListSource, SourceError};

/// Hands back the same answer on every fetch.
#[derive(Debug, Clone)]
pub struct FixedListSource(pub Result<ListSnapshot, SourceError>);

impl ListSource for FixedListSource {
    fn fetch(&mut self) -> Result<ListSnapshot, SourceError> {
        self.0.clone()
    }
}
