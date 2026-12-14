# `ios`

Thin native layer in Swift. All logic lives in `crates/`.

| Folder | What goes here |
|---|---|
| [`App/`](App/) | Container app: a status screen and the filter activation. |
| [`PacketTunnel/`](PacketTunnel/) | `NEPacketTunnelProvider` extension that filters DNS on the device. |

The exact mechanism is still to be validated (see [ADR 0004](../docs/adr/0004-ios-after-android.md)): Apple limits content filters to supervised devices and we don't want to send DNS queries to our server.
