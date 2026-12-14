# `ios/PacketTunnel`

`NEPacketTunnelProvider` extension ([ADR 0009](../../docs/adr/0009-ios-local-dns-packet-tunnel.md)). Only DNS enters the tunnel:

- `TunnelSettings`: one virtual resolver address (`198.18.0.1`) with a single `/32` route, set as the DNS server for every domain (`matchDomains = [""]`).
- `PacketTunnelProvider`: starts the core (list and candidate queue in the App Group, shipped list and popular-domains file in the extension bundle, the opt-in from the App Group's defaults, `CondorApiBase` from the build), then passes every packet to `handleDnsPacket`. `reply` is written back; `forward` goes to `UpstreamResolver` and its answer back through `relayAnswer`; `ignore` is dropped (not UDP). After each batch it asks `takeBlockNotice` and posts the local notification. Syncs at start and every hour on its own queue (list, signals and, with the opt-in, candidates), never on the packet path. Answers the app's provider messages: status, and the opt-in turned on or off.
- `UpstreamResolver`: UDP to `1.1.1.1` with `NWConnection`, 5 s timeout.

Rules: no `if` about domains or lists here (that is Rust); any failure lets the query through; logs carry error kinds only, never a queried name.

Memory: the core peaks at 12.0 MB with a 1,000,000-entry list on macOS, 16.0 MB with the opt-in on (the popular-domains set adds 4 MB; [measurement](../../crates/condor-ffi/README.md#memory)); the extension's limit is about 50 MB. Not measured on a device yet.
