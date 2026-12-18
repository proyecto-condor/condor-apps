# `ios/MessageFilter`

SMS/MMS filter extension (`ILMessageFilterExtension`, IdentityLookup). iOS gives it only messages from unknown senders, and only after the person turns it on in *Ajustes › Apps › Mensajes › Desconocidos y spam › Filtro de SMS*.

- `MessageFilterExtension`: hands the message text to the core's `classifyMessageText`, which extracts the links (defanged forms included) and answers `junk` when one is on the list. Otherwise `none` (iOS shows the message normally).
- Offline only. It never calls `deferQueryRequestToNetwork`: Apple's deferral would send the sender and the whole text to a server.
- The list: the one the tunnel keeps in the App Group (read-only here), or the shipped `threat-list.txt` if the tunnel never ran.
- Keeps nothing and logs no part of a message.

## Why it sends no links

The plan was to queue the links of a junk message (link, domain, hour; never the sender or the text) for the app to send with the person's opt-in. iOS forbids it: "for privacy reasons, your app extension can't write data to containers shared with the containing app", and it has no network access ([Apple Developer Forums 97953](https://developer.apple.com/forums/thread/97953), quoting the IdentityLookup documentation). So this extension only classifies. Sending SMS links needs another path; see [ADR 0010](../../docs/adr/0010-opt-in-contribution-of-rare-domains-and-sms-links.md).

Not testable in the simulator: it needs a real iPhone with a SIM and the filter turned on.
