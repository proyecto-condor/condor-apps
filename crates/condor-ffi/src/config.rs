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
    /// The folder shared by the app's processes, where candidates wait to be sent.
    pub shared_folder: String,
    /// The popular-domains file shipped with the app (ADR 0010).
    pub popular_path: String,
    pub submission: Submission,
    /// The person turned on "Enviar sitios nuevos para revisión". Off by default.
    pub contribute_browsing: bool,
}

/// Who answers the queries the core allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Resolver {
    /// The native layer forwards them to the network's DNS servers.
    Upstream,
    /// The core answers them itself with a documentation address (mock mode: no network).
    Fake,
}

/// Where candidates go once the person opted in.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum Submission {
    /// `condor-backend` at `base_url` (`CONDOR_API_BASE` of the build).
    Http { base_url: String },
    /// Mock mode: counted on the device, never sent.
    Local,
    /// The build has no endpoint yet: candidates wait in their bounded queue.
    Off,
}
