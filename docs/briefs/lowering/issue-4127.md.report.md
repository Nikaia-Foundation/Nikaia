Result: done
Files: crates/nikaia/src/proofs.rs crates/nikaia/src/bounds.rs crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs
Commit: The walk cache key hashes each file of a package once, not once per keyed file
Body: proofs.rs holds the package's units as an Arc<Vec<Unit>> whose sha256_hex digest is a OnceLock worked out on the first ask and shared by every in_parallel worker (which before also cloned every source text per item); units_here is replaced by units_digests_here (paths and digests); walk_key_asked reads the digests, its key text unchanged byte for byte. WALK_VERSION 7.0 -> 7.1 (y: kept walks still hold, the key reads only x) for pre-push walk-version, as "Walk key and question share one read of facts and ledgers" did. Measured (NIKAIA_LOWER_TIMES=1, cold lower-std --sysroot of a git archive HEAD copy at a203277ab, 4 cores, runs old/new/old): ledger panics on the nikaia-compiler package (285 files) 53.4 s / 46.0 s old -> 36.9 s new; on packages/logic (34 files, sv_*) 34.2 s / 36.6 s old -> 33.4 s new (the quadratic part is small at 34 files); wall 230 s / 220 s -> 210 s. Lowered output identical (md5 of every lowered .rs equal).
Fixes: #4127
Tests: cargo test --lib proofs:: bounds:: (5 ok); kept-walk tests a_book_that_lost_a_long_certificate_searches_its_walks_again, a_derived_precondition_drops_only_the_rules_whose_walks_read_it, a_list_returning_change_drops_only_the_rule_walks_that_asked_it pass --both-settings; a_traced_walk_is_adopted_and_loses_no_proof fails (traces: 6, expected 4) on $NIKAIA_OLD at a203277ab too, red on develop, not this change; key compatibility: a two-file package checked by the old binary and then the new one with one NIKAIA_CACHE_DIR writes no new walks entry, and the new binary alone on a fresh cache writes the same walk keys; no new test (key text unchanged, a cost is not a test's, as the issue says); clippy, fmt clean; pre-push green but expectations: a_copy_per_type_reads_a_parameter_only_in_the_arms_it_keeps fails on $NIKAIA_OLD (a203277ab) too, red on develop.
Gate: green
Deviation: the issue forbids changing any lowered file, but pre-push walk-version (owner, 2026-12-15) is red on any staged bounds.rs change, so WALK_VERSION y is raised (7.0 -> 7.1) and lowered/bounds_proven.rs and lowered.rs (its digest) change; the key text and every kept walk stay valid since the key reads only x.
Found: none
Needs: none
Changelog: Faster ledger panics in lower-std: the walk cache key hashes each file of a package once (#4127), about 20 % off that pass on the compiler package.
Issue: rules-gap: the issue's limits (no lowered file changed) clash with pre-push walk-version, which asks a WALK_VERSION raise for any bounds.rs change; the issue did not name it
Comment: none
Friction: the issue names the two packages as "solver" and "logic", but sv_*.nika are in packages/logic, and the other large one in lower-std's output is nikaia-compiler.
Disk freed: scratch lower-std copies removed; target/nikaia-project-tests 599M, / 47G free, no new entry over 100 MB
Reviewed: 4b32451be638948be094db7477d6c062ff92f2cf7ac97653c0f29499871cd615
Pushed: local 9c2465a51601857ff652d131e791c79a131a0476
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
