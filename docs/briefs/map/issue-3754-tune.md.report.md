Result: partial
Files: crates/nikaia-std/src/runtime/table.nika crates/nikaia-std/src/runtime/lowered/table.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/nikaia.proofs benches/map/README.md
Commit: std's map table proves its hot indexes; the switch measured again
Body: Commits: "A mask by a term bounds the name it is bound to, one side read is enough" (the prover and the bounds walk bound `a & m` by `m` where one side is read, with a test that failed before) and this one. `fixed` and `set_ctrl` take their index as a precondition proved at every call; `insert_index` inlined, the growth on a full table out of line (`insert_grown`); `slot` as `offset(!i)`; `remove_at` inlined and reading at the masked bucket. `--bounds` proves 23 of the table's 24 indexes (18 before; reference 15 of 21), 184 of 200 operations; `--asserts` 216 of 216. Against hashbrown (bee8ec24, callgrind, one codegen unit): knuc +3.2 %, churn +3.2 %, std_map brc +4.9 %, 1brc +3.8 %, naive +10.3 %, k-nucleotide -7.9 %, binary-trees 0; naive is past the 5 % line, so the switch stays off develop (benches/map/README.md). Rust added: none.
Tests: the switched map (patch of #3754 on this table, scratch sysroot) passes the tests/compiler programs filtered map, block, budget, drain, hash with their outputs unchanged (229 passed, 0 failed); every workload's output is byte-identical to hashbrown's; a_mask_by_a_term_bounds_the_let_it_names fails on $NIKAIA_OLD (NK1300) and passes; pre-push green with expectations (859 tests) on the compiler commit
Gate: green
Deviation: item 1's second point (insert_at's guard as a precondition) not built: an `assert` at the top of a `mut self` method that reads fields the body changes is no precondition (prover_walk.nika's receiver setup, "No precondition reads them", #2816) and a `pub` method's precondition may not name private fields (ADR-269 D16); the guard stays
Deviation: items 2-4 not done: naive still counts +10.3 % (V1 +9.8 %); the switch is not committed, hashbrown stays in Cargo.toml
Found: none
Needs: none
Changelog: std's map table (not yet under the map) proves 23 of its 24 indexes; the map's switch onto it counts within 5 % of hashbrown except naive 1brc (+10.3 %)
Issue: rules-gap: What is left 1 orders insert_at's guard as a precondition without a probe that one can be written: a `mut self` method's top `assert` over fields it changes is no precondition (prover_walk.nika, #2816) and a `pub` method's may not name private fields (ADR-269 D16); rules-gap: What is left 2 gives no settling check for "inlines less": the profile shows `str/pattern.rs`, `str/iter.rs`, `cmp.rs` and a per-row `memcmp` growing, the table's own lines below hashbrown's (13.1 M against 18.6 M)
Comment: #3754 Tuned (V2): fixed/set_ctrl preconditions, insert_index inlined, slot as `!i`, remove_at inlined; --bounds 23 of 24 indexes. Against hashbrown: knuc +3.2 %, churn +3.2 %, std_map brc +4.9 %, examples/1brc +3.8 %, naive +10.3 %, k-nucleotide -7.9 %, binary-trees 0. naive's gap is outside the table's lines (str pattern/iter, cmp, a per-row memcmp); next: build naive with the table's `@inline(always)` methods as `@inline` hints, as hashbrown's are. Figures in benches/map/README.md.
Friction: `let x: simd::Fixed[u8, 16] = unsafe { simd::load(ctrl, at) }` draws NK1245 while the same `let` inside the `unsafe` block compiles; cost two turns
Friction: `lower-std` stops at the first refusal of a runtime file, so a prover change that a runtime file's new precondition needs takes a bootstrap round with the precondition removed (one extra cycle)
Disk freed: 357 MB of scratch (two sysroot copies, the bench builds, callgrind files); target/nikaia-project-tests 1.8G, / 27G free, no new cache entry over 100 MB
Reviewed: 503ead971e47f4c5664ed5b219883f9c6641ad0585b8eb626e9918c4890fc61d
Pushed: local eded14a373f5c8f2223e33991bc9fe56f4690a20
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Supervisor: 2026-12-14: auto-accepted (Result/Deviation as written)
