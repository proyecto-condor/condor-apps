# 0009 · iOS blocks with a local DNS-only packet tunnel

- **Status:** Proposed (built and tested in the simulator with mocks; not yet validated on a real iPhone, [#8](https://github.com/proyecto-condor/condor-apps/issues/8))
- **Date:** 2026-12-13

## Context

IO-1: block phishing domains across the whole iPhone (Safari, WhatsApp, every app), without sending the user's DNS queries to a Cóndor server, without supervision or MDM, and within the memory limit of a Network Extension.

## Decision

A local `NEPacketTunnelProvider` that carries **only DNS**:

- The tunnel claims one address, a virtual resolver (`198.18.0.1`, RFC 2544 range), with a single `/32` route to it, and sets it as the DNS server with `matchDomains = [""]`. The system sends every DNS query there and no other traffic enters the tunnel.
- The extension reads the packets and hands each one, raw, to the Rust core (`condor-ffi`), which parses IPv4/IPv6 + UDP + DNS, checks the name against the list and answers:
  - listed → `NXDOMAIN`, written straight back into the tunnel, and an anonymous `{hash, hour}` signal is kept;
  - not listed, or anything it cannot read → forwarded untouched.
- Forwarded queries go to `1.1.1.1` over UDP with `NWConnection` (the extension's own traffic bypasses its tunnel); the answer is wrapped back by `relay_answer`.
- On-demand rule `NEOnDemandRuleConnect`: the tunnel comes up with the phone and again if the system stops it.
- The extension logs only error kinds, never a queried name.

## Rejected alternatives

- **`NEDNSProxyProvider`**: only on supervised devices (or with MDM). Our users have personal phones.
- **Content filter (`NEFilterDataProvider` / `NEFilterControlProvider`)**: also supervised-only for this use outside of Screen Time parental controls; parental control is out of scope.
- **`NEDNSSettingsManager` (encrypted DNS to a Cóndor server)**: the server would see every query of every user; breaks "browsing never leaves the device".
- **Full-tunnel VPN that sees all traffic**: more battery and risk, no benefit for domain blocking.
- **Safari content blocker**: Safari only; links opened in WhatsApp's or other apps' web views and app traffic are not covered.

## Measurements

- Core memory (macOS arm64, release, `crates/condor-ffi/examples/list_memory.rs`): 1.2 MB empty, 7.5 MB with 500,000 entries, 11.5 MB with 1,000,000 entries peak footprint. The packet tunnel limit is about 50 MB.
- **Not measured yet:** the extension's own footprint and the added DNS latency on a real iPhone. They need a device and a development team with the Network Extension capability.

## Consequences

- Blocking works for every app, without supervision, and no query leaves for a Cóndor server.
- iOS shows the VPN icon and the app takes the device's single VPN slot: another VPN app displaces Cóndor (same risk as Android, spec §8.1).
- Upstream DNS is `1.1.1.1`, not the network's own servers. Reading the network's DNS (before applying the tunnel settings, and again on network changes) is the next step; doing it wrong would leave the user without DNS on a network change, so it waits for device testing.
- No block page: iOS gives the extension no local web server, so a blocked site fails to resolve (Safari shows "cannot find the server"). The iOS equivalent of AD-4 is local, nothing leaves the phone: the tunnel posts a notification "Sitio bloqueado" with the defanged name (once per site per 10 minutes, at most one every 30 seconds; only if the person allowed notifications, asked once when they turn protection on), and the app shows the last block and today's blocked sites (kept in the tunnel's memory, at most 50, forgotten at local midnight). The brand is not shown: the list holds only hashes.
- Queries over TCP or DNS-over-HTTPS configured by an app or a browser bypass the filter.
- App Store review: a VPN app must be published by an organization account and explain its use as security; the privacy policy must say that no traffic leaves the device.
