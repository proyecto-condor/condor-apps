# 0010 · Opt-in contribution of rare domains and SMS links

- **Status:** Accepted (decided by the project owner on 2026-12-13). Supersedes the part of [ADR 0005](0005-anonymous-signals.md) that says only `{ hash, hour }` of an already-listed domain ever leaves the device.
- **Date:** 2026-12-13

## Context

Cóndor only blocks what is on its list, and a new phishing site is not on it until someone reports it. The phones that meet a fraud first are the best early warning, but Cóndor promised that browsing never leaves the device (ADR 0005, `CLAUDE.md` rule #1).

Two places where people meet new frauds:

- **Sites they open** (the packet tunnel sees each DNS name).
- **Links in SMS from unknown senders.** iOS lets no app read messages. An SMS/MMS filter extension (`ILMessageFilterExtension`) receives a message from an unknown sender only after the person turns it on in *Ajustes › Apps › Mensajes › Desconocidos y spam*, and Apple's only network path for it (deferral) sends the sender and the whole text to a server.

## Decision

Browsing still never leaves the device **unless the person turns contribution on**. Two opt-ins, both off by default, each explained in one line, revocable at any time; turning one off deletes everything waiting in its queue.

1. **"Enviar sitios nuevos para revisión" (browsing).** For each DNS name the phone resolves that is
   - not on the block list,
   - not local or private: single-label, IP literal, `.local`, `.localhost`, `.localdomain`, `.lan`, `.home`, `.internal`, `.intranet`, `.corp`, `.private`, `.home.arpa`, any `.arpa` (reverse lookups) — the backend rejects the same set,
   - not popular: its registrable domain is not in a bundled popular-domains set ([`data/README.md`](../../data/README.md): the Majestic Million, CC BY 3.0, about a million registrable domains stored as 4-byte hash prefixes, 4 MB in memory),
   - not sent before: a bounded local set of hashes (4,096) of what was already sent,

   the phone queues **only the registrable domain** (eTLD+1 by the whole Public Suffix List, private section included) and the hour. On a shared platform the PSL makes the registrable domain the subdomain (`estafa.vercel.app`), which is the indicator. Never a full URL, path, query, the queried subdomain, a device ID or an IP. Without the popular set the feature cannot be turned on.
2. **"Enviar enlaces de SMS para revisión" (SMS links).** The intent: for a message from an unknown sender, send only its links (normalized URL, domain, hour), never the sender or the text. **Not built**: iOS forbids the message filter from writing anywhere its app can read ("for privacy reasons, your app extension can't write data to containers shared with the containing app") and gives it no network ([Apple Developer Forums 97953](https://developer.apple.com/forums/thread/97953), quoting the IdentityLookup documentation). The filter therefore only classifies, offline: a message whose links (defanged forms included) are on the list goes to Junk. Nothing is kept or sent. The toggle is not shown, since it could not keep its promise. The candidate contract already carries `source: "sms"`; a future path (for example the "Report junk" classification extension, which acts only when the person reports a message) needs its own decision.

Upload: `POST {CONDOR_API_BASE}/ingestion/submit-candidates`, JSON, no auth, batches of 1–50, exactly `source`, `items[].domain`, `items[].url` (SMS only), `items[].hour` (`2026-12-13T14:00:00Z`). Items older than the backend accepts (7 days) are dropped unsent. A 4xx drops the batch; 429, 5xx or no network keep it for the next try. Queues are bounded (500 per source, oldest dropped). No domain or URL is ever logged.

## Rejected alternatives

- **Sending every visited domain (or full URLs)**: reconstructs a person's browsing; exactly what Cóndor promised not to do.
- **Opt-out instead of opt-in**: the person would be sending without having decided to.
- **Apple's SMS network deferral**: sends the sender and the full message to our server.
- **Queuing SMS links from the filter anyway**: iOS blocks the write; a toggle that silently does nothing would be a lie.
- **Tranco, Cloudflare Radar or Cisco Umbrella as the popular list**: Tranco states no license; Radar is non-commercial; Umbrella has no redistribution terms.

## Consequences

- `CLAUDE.md` rule #1 changes: browsing never leaves the device unless the person turns contribution on; then only rare registrable domains, as defined here.
- With contribution on, a rare domain the person visits does leave the phone, once, with its hour. Rare means rare by a global list: a small local business or a niche site can be sent. That is the trade the person accepts with the toggle; the store listing and privacy policy must say it.
- Platforms in the PSL's private section (`cloudfront.net`, `vercel.app`, `github.io`, …) make each customer subdomain a registrable domain, so those are sent (once each) when not popular. That is useful (phishing is hosted there) and noisy; the server deduplicates.
- The 4-byte prefixes can collide; a collision only keeps a domain on the phone.
- The popular list ages; `tools/build-popular-domains.sh` rebuilds it.
- App Store privacy: "Browsing History" is collected only with the opt-in, not linked to identity, not used for tracking ([`ios/README.md`](../../ios/README.md#app-store-privacy)).
- Until `condor-backend` is live and `CONDOR_API_BASE` is set in the build, real builds keep candidates in their bounded queue and send nothing. Mock mode replaces the HTTP sink with a local counter; no request is made.
