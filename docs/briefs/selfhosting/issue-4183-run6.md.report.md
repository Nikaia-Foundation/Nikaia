Result: partial
Files: crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_runs_iter_hands_views_of_its_pairs_to_a_closure.nika tests/compiler/tests/a_runs_iter_hands_views_of_its_pairs_to_a_closure.stdout
Commit: A run's iter hands views of any element to a closure as a list's does
Body: 33423353 fixes NK1245 on `xs.iter().position(fn(p) { p.0 == "root" })` over `ref Array[(String, i64)]` (check_core_method.nika: Array::iter's unbound item on a run is now bound for every element, copied_walks only for copied ones); the new test failed on the unfixed compiler (NK1245 at `param` and `pair`). trust.rs moved as trust.nika on local ref wip/4183-trust-run6 (d18700bb1, all callers switched, `nikaia check` clean, rest of crates/nikaia built): not committed to develop, two lowering faults below; working tree back to HEAD.
Pushed: local 33423353
Tests: new a_runs_iter_hands_views_of_its_pairs_to_a_closure and a_runs_iter_hands_its_numbers_to_all_and_any ok --both-settings; lower-std fixpoint unchanged; cargo fmt, pre-push green; trust/panics/LedgerOps/check not committed
Gate: green
Deviation: panics.rs, LedgerOps and the check cut not started (turn budget spent on the trust slice and the checker fix)
Found: `let ys: Vec[String] = [f"{1}"]` then `let f: String? = ys.first()` then `println(f ?? "-")` in `fn main() throws` gives NK1343 (rustc: expected `Option<Text>`, found `Option<&Text>`; lowered `let f: Option<String> = ys.first();`), and so does `let xs: Vec[String?] = ["a", null]` then `let first: String? = xs.first() ?? null` (lowered `or_maybe(index::flat(xs.first()), || None)`); it should print `1` / `a` as the unannotated `let first = xs.first() ?? null` does; cause suspected in the annotated owned text option `let` of a view option (emit_expr.nika emit_expr_after_the_copy / the let's copied_reads fact: `.cloned()` missing), check: lower the probe and look for `.cloned()`; blocks trust.nika:141
Found: crates/nikaia calling a compiler method that its own crate lowers with a lent parameter, `fold(compiler::Provenance::Trusted, fn(all, one) { return all.join(one) })` (ty.nika `pub fn join(self, other: Provenance)`, lowered `other: &Provenance`), lowers `all.join(one)` without `&` (rustc E0308 expected `&Provenance`), while the same program in one crate lowers `all.join(&one)` and prints `u`; traced: lends.nika lends_with answers false for a library method's inferred lending ("waits on the emitter knowing which entry a call goes to", ADR-288) and `by_value` is not spelled in a ledger; no decision yet whether a Nikaia-written library's method lends as lends_in_own; blocks trust.nika:233
Needs: supervisor decision
Changelog: `iter()` over a `ref Array` of any element (tuples, text) hands its elements to a closure as a `ref Vec`'s does; it drew NK1245 (ADR-231 D1).
Issue: fits I1-I13; run 6's order puts trust first, and its two lowering faults stop the remaining items' order though panics/LedgerOps do not need them
Owner: none
Comment: #4183 run 6: trust.nika on local ref wip/4183-trust-run6 (d18700bb1) builds except lowered trust.rs:66 (`let first: String? = literals.first() ?? null`, needs `.cloned()`) and :114 (`all.join(one)`, needs `&one`, a library method's lending); both filed from this run's Found lines; the next run applies it once they are fixed
Friction: `nikaia fmt` of check_core_method.nika re-indents 249 lines of HEAD (bodies under multi-line `if` conditions) though pre-push checks only `cargo fmt`; HEAD's .nika is not fmt-stable, so a minimal edit had to be reapplied on HEAD's text
Disk freed: 0 (target/nikaia-project-tests 3.4G, / 31G free, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-24: accepted; both Found faults are filed as #4563 and #4564 (wip, bug lane), #4183 is blocked on them and run 7 applies the trust draft once they are on develop.
