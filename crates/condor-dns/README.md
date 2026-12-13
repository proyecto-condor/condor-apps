# `condor-dns`

Reads DNS queries and writes the blocking answers (`NXDOMAIN` or the block page's address). No business rules: only the protocol. Used by the mobile filter and the desktop resolver.

```rust
let query = Query::parse(packet)?;
if is_blocked(query.name()) {
    let len = query.write_address(block_page, ttl_seconds, &mut out)?;
}
```

## Rules

- No allocation and no panic for any input. An error means "forward the packet untouched".
- Only standard queries with one question. Records after it (EDNS) are ignored and not echoed.
- `name()` is the name as the client wrote it; normalizing it is `condor-domain`'s job.
- A blocked name gets an empty answer for record types other than the block address's (AAAA, HTTPS, ...), so no record leads past the block page.
- An answer is at most 299 bytes.
- Queried names never appear in `Debug` output.
- It reads DNS payloads. IP and UDP framing belong to the caller.
