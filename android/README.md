# `android`

Thin native layer in Kotlin. All logic lives in `crates/`.

| Folder | What goes here |
|---|---|
| [`app/`](app/) | The single screen ("You are protected"), the VPN permission and the block page. |
| [`vpn/`](vpn/) | Local `VpnService`: captures only DNS traffic and hands it to the core. The rest of the traffic is not touched and does not leave the phone. |

Targets: Android 8+ and low-end devices; < 30 MB of RAM; imperceptible battery impact.
