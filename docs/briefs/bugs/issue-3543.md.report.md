Result: done
Files: crates/nikaia-compiler/src/bounds_frame.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_frame.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_smt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_method_of_a_file_beside_changes_only_what_it_takes_mut.nika tests/compiler/tests/a_method_of_a_file_beside_changes_only_what_it_takes_mut.stdout
Commit: bounds: a method of a file beside changes only what it takes mut, found by its type
Body: bounds_around knew frames and mut receivers only of the file's own methods, so a call of a package method from another file had no frame and fell back to the bare-name rule: a `self` method forgot all of its receiver (the place_clones guard in check_takes), and a `mut self` method named like a std method that keeps lengths (`fill`) forgot nothing, so an index after it was proved unsoundly. BoundsBeside now carries each method's frame as `Type::method` (its `mut` receiver and parameters written whole, nothing for the rest), its `mut`-parameter methods, and its `mut`-receiver names that `keeps_length` keeps (for calls whose type the checker left unnamed). Frames are keyed by type, so another file's `push` does not disable a list's push tracking (a first version used the bare-name set and lost 35 proofs in sv_simplex). WALK_VERSION 3.3 -> 4.0: kept walks may hold the unsound `fill` proof. check_takes, check_core_args, check_core_expr and sv_smt gain proofs; none lost.
Fixes: #3543
Tests: new tests/compiler a_method_of_a_file_beside_changes_only_what_it_takes_mut fails on HEAD 4aa6d01b1 (quiet: self.v[at] and at += 1 checked; changing: t.v[0] proved after a beside fill that empties the list), passes now; lower-std fixpoint stable over two cycles; pre-push green (expectations 937)
Gate: green
Deviation: none
Found: `fn width(name: String) -> i64? { return name.len() as i64? }` with `fn main() throws { println(width("abc") ?? 0) }`, `nikaia run c.nika` on HEAD+this fix: error[NK1343] Internal compiler error, rustc "non-primitive cast: `i64` as `std::option::Option<i64>`"; the compiler's own help says the checker accepted it so it is a Nikaia bug: should either print 3 or be refused by the checker; cause unknown
Needs: none
Changelog: Bounds: a method defined in another file of the package changes only what it takes `mut`; indexes after a call of one that takes nothing `mut` are proved, and one taking `self` `mut` under a std name such as `fill` no longer keeps an unsound proof.
Issue: wrong I7: the cause was not bounding_while/bounding_assume; `lower-std --bounds-trace check_takes.nika:2604` and a two-file probe showed bounds_around (bounds_frame.nika) built frames and changing_receivers only from the file's own methods, so `self.binding(name)` (defined in check_scope.nika) had no frame and the walk forgot all of `self`, the guard with it
Owner: none
Friction: none
Disk freed: none (cache 562M, / 47G free, no new entry over 100 MB)
Reviewed: 34f582d249f7cdfb2566244610ad32c044a009a98e61501a6c1f8bdd438ee7f6
Pushed: local 3a8175ffdeaf62d13e45927cae69687a8f9f9b03
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
