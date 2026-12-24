Result: done
Files: crates/nikaia-std/src/compiler/view_changes.nika crates/nikaia-std/src/compiler/lowered/view_changes.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_view_handed_beside_its_root_lent_mut_is_refused.nika tests/compiler/tests/a_view_handed_beside_its_root_lent_mut_is_refused.stderr tests/compiler/tests/a_view_an_arm_binds_beside_its_root_lent_mut_is_refused.nika tests/compiler/tests/a_view_an_arm_binds_beside_its_root_lent_mut_is_refused.stderr
Commit: Refuse a view handed beside its root lent mut, NK2305 not NK1343
Body: view_changes.nika: a free call that lends a root `mut` now checks each by-reference argument for a bound view into that root (vc_view_beside_mut, vc_fn_lends; VcCall keeps the call's args and lent positions), as vc_receiver_lent already did for methods; a bare `let e = w.m.get(1)` records a lent-only view (vc_view_of), `e ?? ""` hands what `e` views, and an arm body that is no block is walked as one, so `e => w.bump(e)` is checked like `e => { w.bump(e) }`. Probe matrix (let/??/return/match, free and method, bare and braced arms, `??` over a name): all NK2305 now, NK1343 before; scalar control `let k = w.n; bump(w, k)` still runs.
Fixes: #2765
Tests: both new tests fail on the unfixed compiler ($NIKAIA_OLD: NK1343, "the settings disagree") and pass with --both-settings on the new one; the 27 NK2305 tests of tests/compiler pass, --filter view 377, lend 47, mut 160 passed, 0 failed; pre-push green, expectations green (845); lower-std with the new binary refuses nothing in the compiler, fixpoint holds
Gate: green
Deviation: none
Found: a match arm that yields an element of a `ref Vec[String?]` by value lowers to a move rustc refuses: `fn pick(v: ref Vec[String?], j: i64, b: bool) -> String? { let n = match b { true => null, else => v[j], }; return n }` with `fn main() throws { let v: Vec[String?] = ["a", null]; print(pick(v, 0, false) ?? "-") }` gives NK1343 "cannot move out of a shared reference" (HEAD binary); it should either run (print `a`) or be refused by the checker with an NK code, never NK1343 (CLAUDE.md: NK1343 is an internal error); lowered as `_ => *nikaia_std::index::get(&v, ...)`; suspected the arm-value copy in the lowering of an index read (unchecked which file)
Found: `let n = v[j]` of a `ref Vec[String?]` lowers to Rust with mismatched types: `fn pick(v: ref Vec[String?], j: i64) -> String? { let n = v[j]; return n }` with `fn main() throws { let v: Vec[String?] = ["a", null]; print(pick(v, 0) ?? "-") }` gives NK1343 "mismatched types, expected enum `std::option::Option<_>`" on `return n` (HEAD binary); it should print `a` or be refused with an NK code; cause unknown
Needs: none
Changelog: A `mut` lend beside a view of its root is refused — A call such as `bump(w, e)` where `bump` takes `mut w` and `e` views into `w` (a `let` or a match arm bound from `w.m.get(1)`) is now refused with NK2305 by the checker instead of failing in rustc with NK1343 (#2765).
Issue: met I1-I7; the issue named NK2106 as the analogue, the spec's code for this case is NK2305 (30-nikaia-tooling.md already lists the method forms), so the refusal uses NK2305
Owner: none
Comment: none
Friction: scripts/probe.nika --file refuses a path outside the repo, so the probes ran with `nikaia run X.nika` in the scratch directory; `nikaia test --bless` does not record a refusal, `--bless-stderr` does
Disk freed: none; cache 1.6G, disk 7.8G free, no new cache entry over 100 MB
Reviewed: 5cdcf9cad31da79a62a2625492c6943c34e8536129fec6bbdf14429b17513aea
Pushed: local 3a78bf14b497b6d45b68e412831cbde38df3dd0c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
