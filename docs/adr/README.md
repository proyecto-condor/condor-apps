# Architecture decisions (ADR)

Read them before touching their area. To propose one, copy the [template](0000-template.md) with the next number and open a PR.

| ADR | Decision | Status |
|---|---|---|
| [0001](0001-rust-core-and-thin-native-layers.md) | Rust core and thin native layers | Accepted |
| [0002](0002-shared-rust-core.md) | The Rust core lives here and the desktop app shares it | Proposed |
| [0003](0003-local-dns-filtering-on-android.md) | Local DNS filtering with VpnService on Android | Proposed |
| [0004](0004-ios-after-android.md) | iOS after Android | Superseded by 0008 |
| [0005](0005-anonymous-signals.md) | Anonymous signals: only hash and hour | Proposed; "only hash and hour" superseded by 0010 for opted-in contribution |
| [0006](0006-english-for-code-and-docs.md) | English for code and docs, Spanish only for what people read | Accepted |
| [0007](0007-condor-wide-working-rules.md) | Cóndor-wide working rules | Accepted |
| [0008](0008-ios-first-android-paused.md) | iOS first for now; Android paused | Accepted |
| [0009](0009-ios-local-dns-packet-tunnel.md) | iOS blocks with a local DNS-only packet tunnel | Proposed |
| [0010](0010-opt-in-contribution-of-rare-domains-and-sms-links.md) | Opt-in contribution of rare domains and SMS links | Accepted |
| [0011](0011-android-local-vpn-app.md) | Android: a local VPN app in Kotlin | Proposed |
| [0012](0012-signed-list-bytes.md) | What the list signature covers | Proposed |
