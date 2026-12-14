# 0002 · The Rust core lives here and the desktop app shares it

- **Status:** Proposed
- **Date:** 2026-12-07

## Context

Mobile and desktop decide exactly the same way what to block. Duplicating that code would be the fastest way to end up with a phone that blocks and a computer that doesn't.

## Decision

`condor-domain`, `condor-engine`, `condor-dns` and `condor-adapters` live in `condor-apps/crates/`. `condor-desktop` consumes them as a git dependency pinned to a tag. If the core grows or third parties use it, it is extracted to a `condor-core` repository.

## Rejected alternatives

- **A `condor-core` repository from day one**: cleaner, but one more repo to coordinate before there is any code.
- **Copying the code**: it diverges.

## Consequences

- A core change that breaks the desktop app is caught in the desktop CI when the tag is bumped.
- Version the core with `core-vX.Y.Z` tags.
