---
agent: builder
model: opus
max_turns: 200
budget_usd: 30
effort: medium
---

# Issue #4437

Issue #4437 is your work order. It is inlined below with its comments; a later
comment that changes the issue wins.

## Pinned compiler (#4192)

This lane works against a pinned compiler: `nikaia` on your PATH is `target/pin/sat-search/nikaia`, built from c7a02671 (`docs/briefs/sat-search/pin.txt`). While your change lies only in `packages/logic/` (and documentation), test inside `packages/logic` with `nikaia test --filter NAME`, the whole package once before the commit, and build no compiler and run no `lower-std`: the driver's short checks are then the package's `nikaia test` with the pin, and it merges no `develop`. A change outside `packages/logic/` takes the usual cycle.
