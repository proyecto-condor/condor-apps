use thiserror::Error;

/// The caller forwards a packet it cannot read: a failure here never blocks the user (CO-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum DnsError {
    #[error("packet ends before the question does")]
    Truncated,
    #[error("not a standard query with one question")]
    Unsupported,
    #[error("name cannot be read as a host name")]
    InvalidName,
    #[error("output buffer is too small")]
    BufferTooSmall,
}
