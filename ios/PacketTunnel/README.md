# `ios/PacketTunnel`

`NEPacketTunnelProvider` extension ([ADR 0009](../../docs/adr/0009-ios-local-dns-packet-tunnel.md)). Only DNS enters the tunnel:

- `TunnelSettings`: one virtual resolver address (`198.18.0.1`) with a single `/32` route, set as the DNS server for every domain (`matchDomains = [""]`).
- `PacketTunnelProvider`: starts the core (list kept in the App Group, shipped list in the extension bundle), syncs once, then passes every packet to `handleDnsPacket`. `reply` is written back; `forward` goes to `UpstreamResolver` and its answer back through `relayAnswer`; `ignore` is dropped (not UDP). Answers the app's status request.
- `UpstreamResolver`: UDP to `1.1.1.1` with `NWConnection`, 5 s timeout.

Rules: no `if` about domains or lists here (that is Rust); any failure lets the query through; logs carry error kinds only, never a queried name.

Memory: the core peaks at 11.5 MB with a 1,000,000-entry list on macOS ([measurement](../../crates/condor-ffi/README.md#memory)); the extension's limit is about 50 MB. Not measured on a device yet.
