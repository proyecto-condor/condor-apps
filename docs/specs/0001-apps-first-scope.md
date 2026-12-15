# Spec 0001 · `condor-apps` · First scope

> **Status:** draft · **Architecture:** [architecture.md](../architecture.md) · **Contract with the backend:** [backend spec §3.5](https://github.com/proyecto-condor/condor-backend/blob/main/docs/specs/0001-backend-first-scope.md)

## 1. Goal

An app that installs in a minute, asks for one permission and, without the user doing anything else, blocks phishing sites and malicious downloads before they load.

## 2. Out of scope

Accounts, settings, statistics for the user, file antivirus, ad blocking, parental control, filtering paths inside a legitimate domain.

## 3. Rust core requirements

| ID | Requirement |
|---|---|
| CO-1 | `Domain` normalizes (lowercase, punycode, no trailing dot) and rejects invalid input. |
| CO-2 | `match_domain` checks the domain and its parents (`a.b.falso.com` → `b.falso.com` → `falso.com`) and honors the exceptions list. |
| CO-3 | Hash: first 8 bytes of the SHA-256 of the normalized domain; binary search over a sorted `Vec<u64>`. |
| CO-4 | `sync_list` requests the delta, verifies the Ed25519 signature and applies it; on any error it keeps the previous list. |
| CO-5 | Signals: bounded local buffer, sent in batches; only `{ hash, hour }`. |
| CO-6 | No panics on the hot path: every error becomes "allow and log". A Cóndor failure never leaves the user without internet. |

## 4. Android requirements

| ID | Requirement |
|---|---|
| AD-1 | Local `VpnService` that captures only DNS and forwards what is allowed to the original DNS. |
| AD-2 | Install: open → accept the VPN permission → "You are protected". |
| AD-3 | Starts with the phone and recovers if the system kills it. |
| AD-4 | Block page: "Cóndor blocked this site because it impersonates {brand}". |
| AD-5 | Android 8+; < 30 MB of RAM; no noticeable battery drain on a low-end device. |
| AD-6 | Distribution: Play Store and a downloadable signed APK. |

## 5. iOS requirements (after Android)

| ID | Requirement |
|---|---|
| IO-1 | Validate the mechanism (local network extension) that blocks without sending queries to our server. |
| IO-2 | Same experience: one screen, one permission (VPN), plus notifications for blocks, asked in the same step. A settings sheet (gear) holds the opt-in "Enviar sitios nuevos para revisión" ([ADR 0010](../adr/0010-opt-in-contribution-of-rare-domains-and-sms-links.md)) and how to turn on the optional SMS filter, which iOS enables in its own Settings. |
| IO-3 | Block experience without a block page (AD-4 on iOS): a local notification with the defanged site, and the last block and today's list in the app. Nothing leaves the phone ([ADR 0009](../adr/0009-ios-local-dns-packet-tunnel.md)). |
| IO-4 | Optional SMS filter: messages from unknown senders whose links are on the list go to Junk, decided offline. No message, sender or link leaves the phone (iOS forbids the extension from sharing data, ADR 0010). |

## 6. Acceptance criteria

1. With the app active, opening a listed test domain shows the block page; an unlisted one loads normally.
2. With no network to the backend, protection continues with the last list.
3. A list with an invalid signature is rejected.
4. What leaves the phone in a signal is only `{ hash, hour }` (verified with an e2e test).
5. Measured on a low-end Android: RAM < 30 MB and added DNS latency < 5 ms.

## 7. Milestones

| Milestone | Deliverable |
|---|---|
| M1 · Core | `condor-domain` + `condor-engine` with tests; CI with `fmt`, `clippy -D warnings`, `test`, `cargo deny`. |
| M2 · Sync | Adapters and signed fixtures; e2e against a fake backend. |
| M3 · Android | Local VPN + single screen + block page. |
| M4 · Closed beta | Team's family and friends; battery and memory measurement. |
| M5 · iOS | Prototype of the mechanism and decision (ADR). |

## 8. Risks and open questions

1. Another active VPN displaces Cóndor (Android allows only one).
2. Android's strict "Private DNS" bypasses the filter.
3. Phishing hosted on paths of legitimate domains (`sites.google.com/...`, Drive) can't be blocked by DNS: it is reported to the provider.
4. Google Play policy for apps with `VpnService`: justify the use as security.
