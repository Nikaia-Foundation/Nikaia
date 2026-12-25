**(1) Cost:** waiting on builds and the release perfgate, then finding where check.gate's extra instructions went. One cycle was lost because `lower-std` refused the `BoundsWalk` half of the fix.

**(2) Looked up:** how perfgate counts check.gate (release compiler, empty cache, per token), that the counters read `NIKAIA_BOUNDS_COUNT` on every call, and that `ProofsThread` is built only in `proofs_thread()`.

**(3) Checks:** callgrind on the fast build, the counter run, perfgate on three rows, three counter tests, clippy, fmt and pre-push. None was clearly wasted. The attempt to fetch develop's CI perf log failed (404) and gave nothing.

**(4) One change:** have the driver put develop's own check.gate count and per-token rate in `qa-input.txt`. That shows at once how much of a red row is the lane's.

**(5) Issue:**
- `rules-gap`: the QA input lacked develop's figure, and the earlier green runs of the batch logged no counts to compare against.
- `knowledge: CI and caches | a local check.gate count with target/fast/nikaia under valgrind (env -i, empty NIKAIA_CACHE_DIR) came within 0.5 % of the release count.`

**(6) Traps:**
- `Fact: Ledger and bounds proofs | A field set from env::var in BoundsWalk made lower-std refuse three index sites with NK1302 (outside data), in bounds_walk.nika and bounds_rules.nika (2026-12-25, run before afb8ee13).`

**(7) Work area:**
- `Fact: Ledger and bounds proofs | check.gate was 1122020903 instructions, +1.96 % per token against a 2 % limit, at afb8ee13 (2026-12-25, perfgate --only check.gate, release).`
- `Fact: Ledger and bounds proofs | logic::sv_count and env::var cost about 320 instructions a call; check.gate still makes about 1500 such calls from bounding_asked (2026-12-25, 64e57463f5).`
- `Fact: Ledger and bounds proofs | ProofsBook.named (#3399) had no hit in check.gate (no book.named count) while proofs_named_keep and proofs_named_again cost about 1.7M instructions (2026-12-25, 64e57463f5).`
