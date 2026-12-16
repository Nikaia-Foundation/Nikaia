Result: done
Files: Cargo.lock crates/nikaia-std/Cargo.toml crates/nikaia-std/src/block.rs crates/nikaia-std/src/hash.rs crates/nikaia-std/src/map.rs crates/nikaia-std/src/regex.rs benches/map/measure.nika benches/map/switch.patch benches/map/README.md
Commit: std's map runs on its own table written in Nikaia, not on hashbrown's
Body: Two commits. (1) "std's map table keeps its insert out of line; same_text checks the query's length": naive's closure was not inlined into block_on because the table's `insert` (inline(always)) put a whole second probe into the loop through a vacant entry's insert_entry; MapTable::insert is now @inline(never) (naive 391.62 M -> 383.86 M), and same_text checks `len < 8` (4, 1) for `n < 8`, the same once n == len and still proved, but loop-invariant, so LLVM folds it (394.97 M -> 391.62 M). (2) this commit applies switch.patch: map.rs holds runtime::MapTable, hashbrown leaves nikaia-std's Cargo.toml and Cargo.lock; measure.nika now reverses switch.patch for the hashbrown side. Figures against hashbrown (measure.nika, 1 unit, opt 3): knuc +1.0 %, churn +3.5 %, std_map brc +2.5 %, 1brc +3.3 %, naive +3.7 %, k-nucleotide +3.3 %, binary-trees 0.0 %; outputs byte-identical. --bounds of runtime/table.nika 25 indexes, 24 proved (reference 15 of 21); 212 operations, 195 proved; --asserts 230 of 230. Rust left in map.rs is the platform layer (ADR-platform-layer-v1): trait glue (Iterator, Index, Clone, Debug, PartialEq, FromIterator, Extend, IntoIterator, Drop, Send, Sync) and the borrows of a slot the table hands out, for #557 / #125. Figures and ruled-out variants in benches/map/README.md.
Fixes: #3754
Tests: tests/compiler --both-settings --filter map/block/budget/drain/hash 237 passed 0 failed (item 3's two tests included, outputs unchanged); it maps_hashbrown:: 4 passed; nikaia-std --lib map:: 0 tests; cargo clippy --all-targets -D warnings clean; cargo fmt --all; pre-push green (expectations 875); lower-std fixpoint clean; no fails-before run (a performance change, measured instead)
Gate: green
Deviation: What is left item 3 (the entry works the slot address out once) measured and not applied: holding the slot beside the index saves 0.07 M on naive (381.73 M against 381.80 M) since LLVM recomputes the address from the index anyway, and making it in each with_key! arm brings back str::lines()'s per-row memcmp (404.99 M)
Deviation: nikaia-std no longer names hashbrown in its Cargo.toml, but still reaches it through tether (cargo tree -p nikaia-std -i hashbrown@0.17.1: hashbrown v0.17.1 <- tether <- nikaia-std, task-block)
Found: crates/unsafe/tether still depends on hashbrown 0.17 only for `impl Rebase for hashbrown::HashMap` (crates/unsafe/tether/src/lib.rs:1140) and its test `a_hashbrown_map_of_views_is_rebased_without_a_copy`; since std's map is runtime::MapTable no Nikaia type is a hashbrown::HashMap, so removing the impl and the dependency (tether's Cargo.toml) drops hashbrown from nikaia-std's build: `cargo tree -p nikaia-std -i hashbrown@0.17.1` prints today `hashbrown v0.17.1 └── tether v0.1.0 ├── nikaia-std v0.1.0 └── task-block v0.1.0`, it should print nothing; traced by cargo tree and grep (no other `hashbrown::` in crates/)
Needs: none
Changelog: std's map runs on its own Swiss table, hashbrown's RawTable written in Nikaia (runtime/table.nika); hashbrown leaves nikaia-std; within 3.7 % of hashbrown's instructions on every map workload, outputs and iteration order unchanged.
Issue: wrong I4a: Today says hashbrown is a dependency of nikaia-std only for map.rs, but tether depends on it (Rebase for hashbrown::HashMap) and nikaia-std depends on tether; wrong I7: What is left item 3's ~6 instructions a row for the index-to-slot address were 0.07 M, and item 1's growth was the vacant insert's second probe, not find_index
Owner: none
Comment: none
Friction: switch.patch's Cargo.lock hunk no longer applied on develop (float-lanes had joined nikaia-std's dependencies), so measure.nika stopped at once until the hunk's context was refreshed by hand
Disk freed: target/map-measure 199M deleted; target/nikaia-project-tests 2.2G; / 6.6G free of 252G; no new cache entry over 100 MB
Reviewed: 57850368cf5513bff5dc28da428c9a9e659d872d612001c43ce342a08385eec9
Pushed: local bfdf830bef48b226cd46a203bc929d20ab1f0940
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
