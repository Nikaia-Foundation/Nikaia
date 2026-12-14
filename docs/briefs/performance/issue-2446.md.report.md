Result: done
Files: crates/nikaia/src/project.rs crates/nikaia-std/src/compiler/project_lower.nika crates/nikaia-std/src/compiler/lowered/project_lower.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_fresh_project_infers_its_ledger_once.nika tests/compiler/tests/a_fresh_project_infers_its_ledger_once.stdout
Commit: A fresh project's lowering is recorded once nikaia.proofs is written, so its ledger is inferred once per build
Body: Reproduced on a HEAD build: a copy of examples/calc without nikaia.proofs, `NIKAIA_WRAPPER_TRACE=F nikaia build`, traced `calc ledger inferred` / `calc lowered` / `calc ledger inferred`; expected one inference per crate per build (#2395). Cause traced: project_lower_made (project_lower.nika) records only when LowerHost::proofs_settled holds, which is false while nikaia.proofs is absent (as_recorded), and the committed proofs' digest is in the key (ADR-270 D4, D22), so the wrapper misses. Fix: a lowering whose proofs are not settled now calls the new host method record_once_proofs_written, which holds a PendingRecord (unit, source, reads, choices, artifacts) in Lowered; DriveHost::write_ledgers records it after write_proofs, under the digest of the file just written and only where book.as_recorded(root) holds (the supervisor's condition: the entry only once its file exists). LowerHost::record's artifact building is split into artifacts_of/reads_taken, shared by both paths. After: one `calc ledger inferred`, the wrapper hits. Rust added: PendingRecord and the host method in crates/nikaia/src/project.rs (the cache and host are Rust).
Fixes: #2446
Tests: new tests/compiler/tests/a_fresh_project_infers_its_ledger_once (fails on the unfixed binary: `app ledger inferred, app ledger inferred`; passes --both-settings after); a_cached_crate_infers_no_ledger and rustc_runs_once_on_the_same_rust green; cargo test -p nikaia --lib project:: 10 passed; clippy -D warnings clean; lower-std fixpoint stable (lowered.rs digest unchanged on the second run); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A program built in a project with no nikaia.proofs yet has its ledger inferred once per build: the lowering's cache entry is recorded once the file is written, so the build's rustc wrapper hits instead of inferring again (#2446).
Issue: complete
Friction: none
Disk freed: scratch probe project and its cargo target removed; target/nikaia-project-tests 1.5G, / 13G free, no new cache entry over 100 MB
Reviewed: a5a185eb4a8e4839cf324a97054b4d86d6b434d25c1f25f48a9b1c556332556b
Pushed: local b048f1f71a470dddd7a685cb9d1b13ad37b53f42
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
