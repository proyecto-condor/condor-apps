# `condor-domain`

Pure, deterministic rules with no IO. Tested with plain values.

## Done

- `Domain`: a normalized domain (lowercase, punycode, no trailing dot). An invalid one cannot be built.
- `DomainHash`: first 8 bytes of the SHA-256 of the normalized domain (DI-2).
- `ThreatList`: hashes of blocked domains and of official domains (exceptions), sorted for binary search.
- `DomainError`: typed errors (`InvalidDomain`, `VersionMismatch`, `VersionNotNewer`).
- `match_domain`: is this domain or one of its parents (`a.b.falso.com` → `falso.com`) listed? If any level is an official domain, it is allowed: an official domain is never blocked.
- `BlockSignal`: the only thing reported on a block (hash and hour). No URL, no device ID.

## Planned

- List version in `ThreatList` (arrives with `ListDelta`).
- `ListDelta::apply`: applies additions and removals; rejects a delta that does not start at the current version.
- `DomainError`: `BadSignature` and the rest of the `ListDelta` errors.

Performance goal: `match_domain` under 1 µs with the list in memory.
