Result: partial
Files: crates/nikaia/src/sysroot.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs
Commit: lower-std places the ledger pass's questions in their files, so the book's rules seeds are read
Body: lower_package ran infer_package_parallel outside proofs::with_units (modules.rs has wrapped it since 4a3e52bcd), so in_unit set no file, proofs_rules_here (proofs_answers.nika) found no file and returned no seeds, proofs_record_rules kept none, and every rules settle ran an unseeded trial from all candidates and then a rerun; now wrapped, and lower-std writes 20 rule seed rows (18 compiler, 2 runtime) that the unfixed compiler drops.
Part: #3399
Pushed: local b91ad113ea35877852997eca82b5347a20900681
Tests: cold lower-std probe (git archive HEAD, fresh NIKAIA_LOWER_CACHE_SALT, load about 3 on 4 cores): ledger panics logic/std was 111.5/56.4 s unfixed and 43.7/39.7 s fixed with seeds; instrumented, rule walks went from 77 s (5,208 walks, SvSimplex 73.7 s) to 4.3 s (958); unfixed binary on the copy with the rows drops all 20 (sysroot::the_committed_rust_is_what_this_compiler_lowers checks this drift, green fixed); lower-std fixpoint clean, lowered/ unchanged; cargo test --lib sysroot:: 8 ok; fmt, clippy, pre-push green
Gate: green
Deviation: no tests/compiler/tests/ test: lower-std placement cannot be shown by a test program; the committed book rows plus the sysroot drift test (it::sysroot) pin it
Found:
Needs:
Changelog: lower-std reads the rule seeds its books keep: the ledger pass of a cold lower-std no longer searches every type's rules from scratch (rule walks 77 s to 4 s on packages/logic)
Issue: wrong I7: no batch halving or eviction today (0 of 5,208 rule walks at 46d4d5fdc evicted, 0 halvings in 581 batches); the cost was unseeded SvSimplex searches from all 968 candidates, because rules_here() is empty in lower-std (sysroot.rs, no with_units)
Comment: #3399 Probe 2026-12-19 at 46d4d5fdc (load about 3): ledger panics 111.5 s logic / 56.4 s std; of it 77 s were rule walks (3,646 new keys, 1,562 stale), none evicted, no halving. Traced: lower-std's ledger pass ran without proofs::with_units, so no seed was ever read. With the fix: 43.7 s / 39.7 s, rule walks 4.3 s. What remains (about 40 s logic) is outside rules_settle and was not traced in this run; the target is about 7.7 s / 7.0 s (a fifth of 45d2736f), measure it with callgrind on bounds::proven_for_lowering next.
Friction: wall times on the shared machine (load 2.4-3) vary by about 20 % between runs of one binary, so only the rule-walk share (instrumented) is a firm figure
Disk freed: none; target/nikaia-project-tests 476M, / 50G free of 252G, no new cache entry over 100 MB
Reviewed: 1feca3a78a67c82740a767622e68754011e2c2232ab77e30fdd8419b16d45d43
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Supervisor: 2026-12-19: accepted as partial; #3399 stays open, its next step (trace the remaining ~40 s of ledger panics outside rules_settle) is prepared by the lane and queued as a new line
