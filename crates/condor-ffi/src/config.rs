/// What the native layer hands the core at start.
#[derive(Debug, Clone, uniffi::Record)]
pub struct CoreConfig {
    /// Where the list in use is kept: the folder shared by the app and the tunnel.
    pub list_path: String,
    /// The published list shipped with the app.
    pub source_path: String,
    pub resolver: Resolver,
    /// The device's offset from UTC, so "blocked today" starts at local midnight.
    pub utc_offset_seconds: i32,
}

/// Who answers the queries the core allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Resolver {
    /// The native layer forwards them to the network's DNS servers.
    Upstream,
    /// The core answers them itself with a documentation address (mock mode: no network).
    Fake,
}
