# 0005 · Anonymous signals: only hash and hour

- **Status:** Proposed. The "nothing else leaves" part is superseded by [ADR 0010](0010-opt-in-contribution-of-rare-domains-and-sms-links.md) when the person opts in to contribution; block signals stay as described here.
- **Date:** 2026-12-07

## Context

Block signals feed detection and reports, but Cóndor promises that the user's browsing does not leave the phone.

## Decision

A signal is `{ hash, hour }`: an 8-byte hash of a domain **that is already on the list** and the rounded hour. No device ID, no URL, no per-user counter. They are sent in batches. The server does not store the IP.

## Rejected alternatives

- **Sending the domain**: it adds no information (the server already knows the list) and increases risk.
- **Sending nothing**: we lose the signal of which threats are active.

## Consequences

- A user's behavior cannot be reconstructed.
- Enabled by default and explained in the privacy policy (pending confirmation in the general spec).
