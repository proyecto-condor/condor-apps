# 0003 · Local DNS filtering with VpnService on Android

- **Status:** Proposed
- **Date:** 2026-12-07

## Context

We need to block sites across the whole phone (browsers, WhatsApp, apps) without root and without sending traffic to a server.

## Decision

A local `VpnService` that intercepts only DNS: queries go through the core and the allowed ones are forwarded to the original DNS. The rest of the traffic does not go through the VPN.

## Rejected alternatives

- **Private DNS pointing to a Cóndor server**: we would see all of the user's queries; it violates privacy.
- **Accessibility service reading URLs**: invasive and fragile; Google restricts it.
- **Full VPN of all traffic**: more battery use and risk, no benefit.

## Consequences

- It conflicts with other active VPNs.
- It can't see paths inside a domain (domains only).
