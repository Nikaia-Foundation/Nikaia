Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs tests/compiler/tests/a_guarded_whole_element_is_in_bounds.nika tests/compiler/tests/a_guarded_whole_element_is_in_bounds.stdout
Commit: A guarded whole-number `for` element proves the index it is used as
Body: Probe (issue's snippet, `nikaia check p.nika`) gave NK1302 "`flags[j]` is not proved in bounds" on HEAD's binary; ADR-396 D2 says the guard `j < 0 || j >= flags.len()` then `continue` proves `flags[j]`. Cause traced: check_core_stmt.nika recorded a `for` element's type in `whole_lets` only for a text/list or a non-whole type, and prover_walk.nika prover_for put a binding into `scope.ints` only for a range or an `enumerate` index, so lin_term had no term for `j`. Fix: the checker records whole-number elements too, and prover_for (new prover_whole_element) puts a whole-number element, not over a range, into `ints` as loose (no value pinned), unsigned ones not negative. `for j in at` and `for j in at.iter()` both pass; an unguarded or upper-only guard is still NK1302.
Fixes: #2393
Tests: new tests/compiler/tests/a_guarded_whole_element_is_in_bounds (NK1302 at both loops on $NIKAIA_OLD, green with the fix, --both-settings); nikaia test --filter bound 86, guard 56, element 94, prove 156, prove_for, in_bounds all pass; lower-std fixpoint stable (second build changed no lowered file); pre-push green
Gate: green
Deviation: none
Found: A view of a `mut`-lent argument's field passed beside it lowers to Rust that rustc refuses, NK1343 instead of a refusal or a copy: `use std::collections` / `struct W { m: collections::BTreeMap[i64, String], n: i64, }` / `fn bump(mut w: W, e: String) { w.n += e.len() }` / `fn make() -> String { let mut s = String(); s.push_str("ab"); return s }` / `fn main() throws { let mut w = W { m: collections::BTreeMap(), n: 0 }; w.m.insert(1, make()); let e = w.m.get(1) ?? return; bump(w, e); println(f"{w.n}") }` with `nikaia run` gives `error[NK1343]: Internal compiler error. Rustc output: cannot borrow `w` as mutable because it is also borrowed as immutable` (the compiler's own help calls it a bug); the `match w.m.get(1) { null => {}, e => bump(w, e) }` form fails the same way; it should be refused with an NK code or the view copied (no decision yet which); cause unknown (suspected: the checker's alias check of a `mut` argument against a view of the same root, check with `nikaia check --tethers`)
Needs: none
Changelog: Fixed: a `for` element of a whole-number list (`for j in at`, `at.iter()`) is a whole number of the prover, so a guard on it proves the index it is used as (ADR-396 D2).
Issue: complete
Owner: none
Comment: none
Friction: the first build failed on rustc E0502 from passing `element` (a view of `walk.state`) beside `mut walk`; passing a bool avoided it (filed as Found)
Disk freed: none (target/nikaia-project-tests 1.8G, disk 13G free, no new entry over 100 MB)
Reviewed: 9464b1cd1556213d1864ec79bdd4a4b11091af92b90073132f23b576a4a143cc
Pushed: local a2bed7f0e569adddef9bd851df52d6a488e65ffa
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
