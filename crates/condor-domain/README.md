# `condor-domain`

Pure, deterministic rules with no IO. Tested with plain values.

## Done

- `Domain`: a normalized domain (lowercase, punycode, no trailing dot). An invalid one cannot be built.
- `DomainHash`: first 8 bytes of the SHA-256 of the normalized domain (DI-2).
- `ThreatList`: hashes of blocked domains and of official domains (exceptions), sorted for binary search.
- `DomainError`: typed errors (`InvalidDomain`, `VersionMismatch`, `VersionNotNewer`).
- `match_domain`: is this domain or one of its parents (`a.b.falso.com` → `falso.com`) listed? If any level is an official domain, it is allowed: an official domain is never blocked.
- `BlockSignal`: the only thing reported on a block (hash and hour). No URL, no device ID.
- `ListSnapshot`: a whole published list with its version and publication time; only a newer version replaces the one in use.
- `DailyBlocks`: how many blocks happened during the current local day (the app's status line). It starts again at local midnight.

## Planned

- `ListDelta::apply`: applies additions and removals; rejects a delta that does not start at the current version.
- `DomainError`: `BadSignature` and the rest of the `ListDelta` errors.

Performance goal: `match_domain` under 1 µs with the list in memory.
