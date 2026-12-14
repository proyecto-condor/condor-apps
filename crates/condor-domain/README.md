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
- `Domain::registrable`: the registrable domain (eTLD+1) by the whole [Public Suffix List](https://publicsuffix.org/) (the `psl` crate, private section included), so on a shared platform it is the subdomain: `estafa.vercel.app`.
- `extract_links`: the links in a message, normalized (scheme and host lowercased, host in punycode, no fragment, non-ASCII percent-encoded, at most 2,048 bytes). Reads the forms used to dodge filters: `hxxp`, `[.]`, `(.)`, `{dot}`, `[punto]`, `[:]`, ` . `, zero-width characters, full-width dots, Unicode hosts. A link without a scheme counts only with a real suffix (`banco.com.co`, not `hola.que`); emails are not links. At most 20 per message.
- `PopularDomains`: the bundled popular-domains set, as the first 4 bytes of each `DomainHash`, sorted.
- `SeenDomains`: the bounded set of registrable domains already sent (oldest forgotten first).
- `rare_domain`: the opt-in browsing rule of [ADR 0010](../../docs/adr/0010-opt-in-contribution-of-rare-domains-and-sms-links.md): the registrable domain of a visited name unless it is local (single label, IP literal, `.local`, `.lan`, `.home`, `.internal`, `.intranet`, `.corp`, `.private`, `.localhost`, `.localdomain`, `.arpa`), popular or already sent.
- `RecentBlocks`: today's blocked names (at most 50), for the person's own screen; forgotten at local midnight. `defang`: `login[.]pagos-banco[.]test`.
- `BlockNotices`: when a block becomes a notification: once per site per 10 minutes, at most one every 30 seconds (the latest of a burst wins).
- `Candidate`, `CandidateSource`: what is sent for review (registrable domain, the link only for SMS, the hour). `is_stale`: older than the backend accepts (7 days, less an hour of margin).

## Planned

- `ListDelta::apply`: applies additions and removals; rejects a delta that does not start at the current version.
- `DomainError`: `BadSignature` and the rest of the `ListDelta` errors.

`examples/popular_domains.rs` builds the popular-domains file (`tools/build-popular-domains.sh`); the library itself does no IO.

Performance goal: `match_domain` under 1 µs with the list in memory.
