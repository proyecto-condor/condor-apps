# 0012 · What the list signature covers

- **Status:** Proposed
- **Date:** 2026-12-15

## Context

Every list version is signed with Ed25519 (`condor-backend` ADR 0004), but not which bytes. If the backend signs one serialization and the apps verify another, every real list is rejected and protection freezes on the last one ([#3](https://github.com/proyecto-condor/condor-apps/issues/3)).

## Decision

The signature covers the whole list after the change, in the canonical form of the list file the apps already store (`condor-adapters/src/list_file.rs`):

```text
condor-list 1
version 7
published 1797120000
block 9794031845134fdb
block da0d070ef999ca67
except 21c6f7b83cb58bdb
```

- UTF-8, every line ends in `\n`, no blank lines or comments.
- `block` lines and then `except` lines, each group ascending and without repeats.
- A hash is the 16 lowercase hex digits of the big-endian `u64` (CO-3, DI-2); `version` and `published` are decimal.
- The signature is detached: the 64 bytes of Ed25519 over those bytes. The first line names the format, so a signature of anything else does not verify as a list.
- The app takes a list only if its `version` is greater than the one it holds: an earlier list is authentically signed too.
- A delta carries no signature of its own: the app applies it, rebuilds these bytes and verifies the signature of the new version.
- Over JSON, hashes travel as hex strings. A `u64` does not fit a JSON number: `15712222435864070759` reads as `15712222435864070000` in JavaScript.

[`tests/fixtures/signed-list/`](../../tests/fixtures/signed-list/) holds one signed list both sides test against.

## Rejected alternatives

- Signing the response's JSON: two languages have to agree on key order and number formats.
- Signing the delta: the snapshot needs a second scheme, and a delta applied wrong goes unnoticed.
- A binary encoding: nothing to gain, and one more format than the app already reads.

## Consequences

- DI-3 has to change: `added` and `removed` as hex strings, plus `published` and the changes in exceptions, which are signed too.
- The apps embed the public keys they trust; more than one allows rotation.
- The verifier and the HTTP list source come once this is agreed and `condor-backend` serves a list.
