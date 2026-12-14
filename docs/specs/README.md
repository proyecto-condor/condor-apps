# Specs

| Spec | Status |
|---|---|
| [0001 · First scope](0001-apps-primer-alcance.md) | Draft. Written in Spanish; translated whole when next touched. |

Each spec states: goal, out of scope, requirements with IDs, acceptance criteria, milestones and open questions.

## Implementation status as of 2026-12-13

| Requirement | Status |
|---|---|
| CO-1, CO-2, CO-3 | Implemented in `condor-domain`. |
| CO-4 (`sync_list`) | Not implemented: the signed bytes are not defined yet ([#3](https://github.com/proyecto-condor/condor-apps/issues/3)). |
| CO-5 (signals) | Buffer and batch flush implemented in `condor-engine`; no real sink yet. |
| CO-6 | `check_domain` allows what it cannot read. The rest depends on `condor-ffi`. |
| AD-1 to AD-6 | Not started ([#5](https://github.com/proyecto-condor/condor-apps/issues/5)). `condor-dns` covers the DNS parsing and answering. |
| IO-1, IO-2 | Not started ([#8](https://github.com/proyecto-condor/condor-apps/issues/8)). |

| Milestone | Status |
|---|---|
| M1 · Core | `condor-domain`, `condor-engine` and CI (fmt, clippy, test, cargo deny) are on `main`; `ListDelta::apply` is pending. |
| M2 · Sync | Not done: no adapters or signed fixtures. |
| M3 · Android | Not started. |
| M4 · Closed beta | Not started ([#7](https://github.com/proyecto-condor/condor-apps/issues/7)). |
| M5 · iOS | Not started. |
