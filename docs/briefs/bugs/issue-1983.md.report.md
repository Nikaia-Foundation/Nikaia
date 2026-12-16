Result: done
Files: crates/nikaia-std/src/compiler/locks.nika crates/nikaia-std/src/compiler/lowered/locks.rs crates/nikaia-std/src/compiler/lowered.rs
Commit: A compiler pass entry is tested by a test block in its own file: locks pins the route (ADR-403 D3)
Body: Closed as by design. The Found's probe still gives NK1337 on HEAD 7c1fe6a4: `use compiler::locks` then `fn main() throws { println(locks::with_owner("A", "f")) }`, run through probe.nika. ADR-403 D3 says a tests/compiler program sees only std's public API, and that a compiler pass entry is tested by a `test` block in the compiler package's own file. Step one of the Decided section was already done: `nikaia test --std` runs the compiler package's list (nikaia_run_tests in main.rs, and touch.nika's test blocks run there), so nothing needed wiring. locks.nika now has a test block that pins the route. It calls the pass entry `locking_of` on a call chain a->b->c ending in a door, a recursive pair p<->q and a call to an undescribed function, and it calls the private `with_owner`. The asked comparison of a per-function entry with the whole-package entry (ADR-100 D7) cannot be written yet: no contract pass has a per-function entry. It belongs to the build of ADR-100 D7.
Fixes: #1983
Tests: target/fast/nikaia test --std --filter locks: 1 passed. This is a pin, not a fix: the test block did not exist before, so there was no fails-before run. lower-std fixpoint holds: the second lower-std changed nothing, LOWERED_DIGEST 0938bb17 both times. cargo clippy -p nikaia-std --features compiler -D warnings clean; cargo fmt --all --check clean; pre-push green.
Gate: green
Deviation: the per-function vs whole-package comparison test is not built: no contract pass has a per-function entry yet (ADR-100 D7 is not built); the test block calls the whole-package entry locking_of only
Found: none
Needs: none
Changelog: The compiler's locks pass is tested by a test block beside it, calling its private entries under nikaia test --std (ADR-403 D3)
Issue: broke I5: the issue names neither #1982's pass nor its per-function entry, and no pass has a per-function entry yet (ADR-100 D7 unbuilt), so the Found's test has nothing to compare; wrong I7: "the compiler .nika is no package" is outdated, crates/nikaia-std/src/compiler/nikaia.toml exists, and the actual reason is ADR-403 D3 (a tests/compiler program sees std's public API only)
Comment: #1983 Route pinned: locks.nika's test block calls locking_of and the private with_owner under `nikaia test --std --filter locks`. The per-function vs whole-package comparison waits for ADR-100 D7's per-function entries, which no pass has yet.
Friction: none
Disk freed: none (target/nikaia-project-tests 557M, / 20G free, no new entry over 100 MB)
Reviewed: 7aa961ea4f8702efc4962b1f0385e1acfc20104863baeb8e7f4e6f86cbd6e281
Pushed: local 75eff6d402c6fb037f7f1a4b45b443a98b4a61c0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
