use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("invalid domain")]
    InvalidDomain,
    #[error("delta starts at version {delta_from}, but the list is at version {current}")]
    VersionMismatch { current: u64, delta_from: u64 },
    #[error("delta version {delta_version} is not newer than {current}")]
    VersionNotNewer { current: u64, delta_version: u64 },
}
