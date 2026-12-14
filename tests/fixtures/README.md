# `tests/fixtures`

Test data with reserved domains (`*.test`). The test private key is only for tests and is never used in production.

| Folder | What it holds |
|---|---|
| `dns/` | Query payloads captured on loopback from the Windows DNS client (`windows-*`) and c-ares (`c-ares-*`). |
| `lists/` | `test-list.txt`: a list in the `condor-adapters` file format with four `*.test` domains. Each hash has its domain in the comment above it, and a test in `file_list_source` fails if they drift. The iOS app ships it until `condor-backend` distributes signed lists. |
