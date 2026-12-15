# `tests`

Unit tests live in each crate (`#[cfg(test)]` or the crate's `tests/`). Cross-crate tests go here:

| Folder | What it holds |
|---|---|
| [`fixtures/`](fixtures/) | Today: recorded DNS packets. Planned: lists signed with a test key, valid and invalid deltas. |
| [`e2e/`](e2e/) | Planned, empty today: full flow against a fake server (sync, block, report signal). |
